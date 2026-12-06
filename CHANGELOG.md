# Changelog

## 1.0.1 - 2026-12-06

Cartouche now unzips into a folder named `Cartouche` (for example
`C:\Tools\Cartouche`) that keeps its name through updates, instead of a
folder named after the version. To update by hand, close Cartouche, then
unzip a new release into the same place and replace the files.

1.0.0's **Update now** can't install 1.0.1: update by hand once. Close
Cartouche 1.0.0, unzip 1.0.1 (for example into `C:\Tools`), start the new
`Cartouche\cartouche-manager.exe`, then delete the old
`cartouche-1.0.0-windows-x64` folder and any shortcut to it.

## 1.0.0 - 2026-12-06

First release: the loader, the `cartouche` command line and the Cartouche
manager window for Windows. On first start the manager walks you through
setup: the Wonderdraft folder, then the loader. It says when a newer Cartouche is
released and updates its loader copy itself once Wonderdraft is closed.

**Update now** downloads the new release, checks it against `SHA256SUMS`,
replaces Cartouche's files and restarts it, on request only.

**Browse** shows each listed mod's GitHub stars and downloads, from a
stats file the community list updates once a day, and sorts by Popular,
Newest or Name.
