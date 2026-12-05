extends Node

# Throwaway fixture mod for the hash-speed case (Task 1, step 6). Times the
# bridge's pure-GDScript SHA-256 over <mod_dir>/sample.txt (a copy of the
# bridge script, put there by tools/fixture.py) and checks whether this
# engine's File has get_sha256. Writes <mod_dir>/result.json.
# _rotr, _sha256, _hex and the constants are copied from
# Worldmap MCP's bridge script (our MIT code; NOTICE.md).

const MASK32 = 0xFFFFFFFF
const SHA256_K = [
	0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
	0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
	0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
	0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
	0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
	0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
	0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
	0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]
const SHA256_H0 = [
	0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
]

var _mod_dir = ""


func _cartouche_init(info):
	_mod_dir = info["mod_dir"]


func _ready():
	var path = _mod_dir + "/sample.txt"
	var f = File.new()
	var result = {"has_get_sha256": f.has_method("get_sha256")}
	if f.open(path, File.READ) != OK:
		result["error"] = "cannot read sample.txt"
	else:
		var data = f.get_buffer(f.get_len())
		f.close()
		result["size"] = data.size()
		var start = OS.get_ticks_msec()
		result["digest"] = _hex(_sha256(data))
		result["pure_ms"] = OS.get_ticks_msec() - start
		if result["has_get_sha256"]:
			start = OS.get_ticks_msec()
			result["native_digest"] = f.call("get_sha256", path)
			result["native_ms"] = OS.get_ticks_msec() - start
	var out = File.new()
	if out.open(_mod_dir + "/result.json", File.WRITE) == OK:
		out.store_string(to_json(result))
		out.close()


func _hex(bytes):
	var digits = "0123456789abcdef"
	var out = ""
	for i in range(bytes.size()):
		out += digits.substr(bytes[i] >> 4, 1) + digits.substr(bytes[i] & 15, 1)
	return out


func _rotr(x, n):
	return ((x >> n) | (x << (32 - n))) & MASK32


# FIPS 180-4 over 64-bit GDScript ints, masked to 32 bits.
func _sha256(data):
	var msg = PoolByteArray()
	msg.append_array(data)
	var bit_length = data.size() * 8
	msg.append(0x80)
	while msg.size() % 64 != 56:
		msg.append(0)
	for i in range(7, -1, -1):
		msg.append((bit_length >> (i * 8)) & 0xFF)
	var h = SHA256_H0.duplicate()
	var w = []
	w.resize(64)
	for offset in range(0, msg.size(), 64):
		for t in range(16):
			var o = offset + t * 4
			w[t] = (msg[o] << 24) | (msg[o + 1] << 16) | (msg[o + 2] << 8) | msg[o + 3]
		for t in range(16, 64):
			var s0 = _rotr(w[t - 15], 7) ^ _rotr(w[t - 15], 18) ^ (w[t - 15] >> 3)
			var s1 = _rotr(w[t - 2], 17) ^ _rotr(w[t - 2], 19) ^ (w[t - 2] >> 10)
			w[t] = (w[t - 16] + s0 + w[t - 7] + s1) & MASK32
		var a = h[0]
		var b = h[1]
		var c = h[2]
		var d = h[3]
		var e = h[4]
		var f = h[5]
		var g = h[6]
		var hh = h[7]
		for t in range(64):
			var S1 = _rotr(e, 6) ^ _rotr(e, 11) ^ _rotr(e, 25)
			var ch = (e & f) ^ ((~e) & MASK32 & g)
			var temp1 = (hh + S1 + ch + SHA256_K[t] + w[t]) & MASK32
			var S0 = _rotr(a, 2) ^ _rotr(a, 13) ^ _rotr(a, 22)
			var maj = (a & b) ^ (a & c) ^ (b & c)
			var temp2 = (S0 + maj) & MASK32
			hh = g
			g = f
			f = e
			e = (d + temp1) & MASK32
			d = c
			c = b
			b = a
			a = (temp1 + temp2) & MASK32
		h[0] = (h[0] + a) & MASK32
		h[1] = (h[1] + b) & MASK32
		h[2] = (h[2] + c) & MASK32
		h[3] = (h[3] + d) & MASK32
		h[4] = (h[4] + e) & MASK32
		h[5] = (h[5] + f) & MASK32
		h[6] = (h[6] + g) & MASK32
		h[7] = (h[7] + hh) & MASK32
	var out = PoolByteArray()
	for word in h:
		out.append((word >> 24) & 0xFF)
		out.append((word >> 16) & 0xFF)
		out.append((word >> 8) & 0xFF)
		out.append(word & 0xFF)
	return out
