# Rules for mods

What a Wonderdraft mod may never do, and what being a mod author means.

Cartouche is unofficial. It is not made, sponsored or endorsed by
Megasploot or Tailwind Games, LLC, who make Wonderdraft. These rules keep mods on the right side of
Wonderdraft's author and its users. Every mod follows them, listed or not.

## Never

- **Ship Wonderdraft's files.** No part of Wonderdraft goes in a mod: not
  its program or pack, not its scripts, not its art. Cartouche refuses
  packages holding `Wonderdraft.exe`, `Wonderdraft.x86_64` or
  `Wonderdraft.pck`.
- **Extract Wonderdraft's art.** Nothing that reads Wonderdraft's own
  textures, symbols or other built-in art out of its pack, or saves them
  anywhere.
- **Make maps for people who don't own Wonderdraft.** Nothing that lets
  someone without their own copy build or render Wonderdraft maps, as a
  service or otherwise. Generating and exporting maps inside your own
  copy, with Wonderdraft's own tools, is fine.
- **Post Wonderdraft's code.** Your mod calls Wonderdraft's classes by name.
  It never copies their code. This guide's [reference](../reference/wonderdraft/README.md)
  gives names and signatures for exactly that reason.
- **Ship what you have no rights to.** Only your own work, or work whose
  licence lets you redistribute it. That includes other people's asset
  packs.
- **Train AI on anyone's art or asset packs.**
- **Listen to the network.** Anything that takes commands takes them only
  from the user's own computer (127.0.0.1), and only with authentication.
- **Pose as official.** Give your mod its own name. "For Wonderdraft" as a
  plain description is fine; Wonderdraft's or Cartouche's name or look
  presented as if the mod were official is not.

## Mods are not sandboxed

A mod is GDScript running inside Wonderdraft, with the same access as
Wonderdraft itself: the user's files, the network, anything the program
can do. Cartouche checks a package's structure and known file names. It
does not review what a script does, and it cannot stop it.

So:

- **You are responsible for your mod.** Write only in your data folder, say
  in your README what your mod touches, and don't surprise anyone.
- **Users choose what to install.** Cartouche shows a notice the first time
  someone turns on a mod that isn't Cartouche's own.

## Be kind to the map

- Make changes undoable when you can. See
  [Placing symbols with undo](../tutorials/placing-symbols-with-undo.md).
- Don't save, overwrite or close the user's map without asking.
- Don't slow the editor down: do heavy work in small steps or on request,
  not in every frame.
