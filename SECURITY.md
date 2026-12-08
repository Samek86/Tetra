# Security

Please don't report security problems in public issues.

Report them privately through GitHub instead: on the
[Security tab](https://github.com/Samek86/Tetra/security) choose **Report a vulnerability**.
Include the Tetra version (Settings › About), your Windows version and the steps to reproduce.

Tetra is based on [Arke](https://github.com/Koimsurai/Arke) (AGPL-3.0). A problem that is in
upstream Arke and not in a Tetra change can also be reported to the
[Arke security tab](https://github.com/Koimsurai/Arke/security).

Only the latest release is supported.

## Official downloads

Tetra does not publish signed releases and does not check GitHub for updates. There is no
Scoop bucket and no winget package for this fork yet. Do not install a build that presents
itself as Tetra from a site other than this repository, and do not use an Arke installer as
Tetra: the two keep separate data folders, but an Arke package is not this program.

## What Tetra does that matters for security

- It sends no telemetry.
- It does not contact GitHub to look for a new version. Update checks are compiled out
  (the release repository is empty).
- It changes the system only for what you turn on or install, and
  [What Tetra changes on your system](docs/system-changes.md) lists all of it: the folder handler
  for your account ("Open folders in Tetra", backed up first and put back when you turn it off or
  run `tetra --restore-explorer`), and with administrator approval its COM class for all users, the
  search service, and what an all-users install writes.
- The context menu extensions of other programs run in a separate `--shell-host` process, not in
  Tetra. Opening a file goes through Windows (`ShellExecuteEx`) from Tetra's own process, which can
  load other programs' extensions there.
- The optional search service runs as a Windows service with administrator rights. It reads the
  file system's master file table and change journal, never file contents, and answers only the
  user who is signed in, over a local named pipe.
- Passwords for SFTP and WebDAV locations are stored in Windows Credential Manager under
  `Tetra:<host>`, and only when you tick "Remember". SFTP host keys are checked against
  `%APPDATA%\Tetra\known_hosts`. Tetra does not read or delete passwords saved by Arke.
- Releases from this repository, if any, are unsigned. Check a download against the SHA-256
  published with it before you run it.
