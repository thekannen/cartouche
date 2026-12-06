# Security

## Reporting a problem

Please report a security problem in Cartouche privately, not in a public
issue: email **security@knownframe.com** with what you found, how to
reproduce it, and the Cartouche version (About in the manager, or
`cartouche --version`).

A malicious or dangerous **mod** is reported the same way. If it is on the
community list, the list's own SECURITY.md says how it gets blocked.

## What Cartouche trusts, and what it doesn't

- **Mods run with full access to your computer**, inside Wonderdraft, like
  Wonderdraft itself. Cartouche does not sandbox them. Turn on only mods from
  authors you trust. Being on the community list is not a security review:
  a listed mod's first version is read before listing; its updates are not.
- **Administrator rights** are asked for once, to write `override.cfg`
  beside Wonderdraft when its folder is protected (Program Files). The
  manager runs `cartouche.exe` from its own folder for that, so keep both
  programs in a folder only you can change.
- **Downloads** are HTTPS only. A mod from the community list must come from
  the listed GitHub repository's own release, and its ZIP must match the
  release's SHA-256. A mod from a pasted link is checked against its
  release manifest when it has one.
- **The loader** starts only the mods the manager planned, after checking
  each mod's files against the hash Cartouche recorded when it last wrote
  the plan (each time the manager opens or you change a mod); a mod whose
  files changed since then is skipped. This catches a half-finished update
  or an accidental edit. It does not protect against other programs on your
  computer: one that can change a mod's files can also open the manager. The
  loader opens no network connection and listens for nothing.
- **Update now** downloads the release's ZIP and its `SHA256SUMS` from the
  same GitHub release and checks one against the other. That catches a
  corrupt or altered download. It does not protect against someone taking
  over the release account, which could change both files. The
  administrator step runs the `cartouche.exe` already installed in your
  folder, never anything downloaded. Nothing is downloaded until you press
  the button.
- **Builds are not code-signed** yet. Windows SmartScreen may warn about an
  unknown publisher. Compare the zip's SHA-256 with `SHA256SUMS` on the
  release page before running it.

## Supported versions

Only the newest release gets fixes. The manager says when a newer one is
out.
