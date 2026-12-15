# What Tetra changes on your system

Nothing unless you ask. This page lists what each choice changes and how it is undone.

Tetra is based on [Arke](https://github.com/Koimsurai/Arke) and keeps its own folders, shortcuts,
service name and COM class, so an installed Arke is left alone.

## Files and shortcuts

- Settings and the search index live in `%APPDATA%\Tetra`. The log lives in `%LOCALAPPDATA%\Tetra`.
- "Start when I sign in to Windows" is a shortcut in your Startup folder, and "Show Tetra in the Start
  menu" one in your Start menu folder. Both are named `Tetra.lnk`.
- Passwords for SFTP, WebDAV and FTP locations go to Windows Credential Manager as `Tetra:<host>`, and
  only when you tick "Remember".

## The installer

The installer, if you use it, adds the uninstall entry Windows lists in Settings › Apps, for your
account, or for all users when you install it there. Only an all-users install asks for administrator
approval; it also writes the COM class described below. The install folder is `Tetra`.

## The search service

Settings › Search › Live updates installs a small Windows service, with administrator approval. It
reads only the file system's change journal and master file table, never file contents, and never
reports names inside other users' profile folders. Windows keeps it under
`HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\TetraIndex`. You can remove it from the same
place. The service program is `tetra-indexd.exe`.

## Open folders in Tetra

The optional "Open folders in Tetra" setting makes Tetra the folder handler for your Windows account.

**For your account**, under `HKEY_CURRENT_USER\Software\Classes`: Tetra adds its own `Tetra` verb to
`Directory` and `Drive` and makes it each class's default verb, so folders and drives other programs
open start Tetra instead of File Explorer. The `Folder` class's `open` and `explore` verbs are not
touched, and there is no per-user COM class, so virtual folders such as Control Panel stay with File
Explorer; anything of that kind that still reaches Tetra is handed straight to File Explorer. The
`opennewwindow` verb of `Folder` is the one `Folder` verb Tetra writes: its command runs
`"<tetra.exe>" --new-window "%1"` with an empty `DelegateExecute`, so File Explorer's "Open in new
window" opens a new Tetra window. For the places Win+E opens (Quick access, Home and This PC) that
verb is set to Windows' own value under their `CLSID`, so Win+E, the taskbar icon, Home and This PC
stay File Explorer's. A value that already says the same is left as it was. A registration an older
Tetra wrote the old way (the `Folder` `open`/`explore` verbs, the per-user COM class) is migrated the
next time Tetra runs with the setting on: what was there before it is put back first, then the `Tetra`
verb is registered. Only with "Win+E and the File Explorer icon open Tetra too", the Win+E handler as
well.

**For programs running as administrator**, such as Task Manager's "Open file location": they don't
read per-user COM classes, so Tetra's folder-open COM class lives under
`HKEY_LOCAL_MACHINE\Software\Classes` (`CLSID` and `AppID`
`{B7E4A1C2-9D30-4F58-8A16-3C5E7D90B214}`, with "run as the signed-in user", so Tetra never runs as
administrator, and permissions that let only administrators and the signed-in user start or call it,
from this PC). Only an all-users install has that: the installer writes it. Turning the setting on or
off never writes machine-wide and never asks for administrator approval; a copy whose exe and folder
only administrators can write can register it only through the explicit "Fix" button Settings shows
for those programs. A per-user install never registers machine-wide and never asks: the class would
point every account at an exe one user can replace, so those programs keep using File Explorer, and
Settings says so. Declining the approval does the same.

**Undoing it.** Whatever was there before is saved to `%APPDATA%\Tetra\folder-handler-backup.json` and
put back exactly when you turn the setting off or run `tetra --restore-explorer`. Turning it off
never asks for approval and leaves any machine-wide class where it is (on its own it opens nothing);
removing Tetra asks to remove it when this copy wrote it and may. A machine-wide
class an older Tetra wrote for a per-user copy is left where it is (removing it would mean running
that replaceable exe as administrator); an administrator can delete the `CLSID` and `AppID` keys
above by hand, or an all-users install overwrites them. Tetra does not restore or remove Tetra's
class.

Tetra also keeps watching for new File Explorer windows for the cases the registration can't reach,
such as `explorer.exe /select,...`. On PCs where Windows sends Win+E straight to File Explorer without
asking the registration (a change Windows has been rolling out since late 2026), Tetra takes Win+E with
a keyboard hook while it runs in the background: it only reacts to E while a Windows key is held and
never records what you type. When File Explorer opens at Home or This PC anyway, the log gets one line
saying how long ago a key and a Windows key reached the hook, and whether Shift, Ctrl or Alt was held
with a Win+E; when the program in front ran as administrator (Windows passes none of its keys to
the hook then), also that program's file name. Where no hook runs, the line says instead what Tetra
read to decide that Windows doesn't send Win+E straight to File Explorer. Each Win+E Tetra takes gets
a line too: how long the hook took, and whether another program's keyboard hook kept the key or sent
it again. The same Windows change sends the taskbar's File Explorer icon straight to File Explorer,
which Tetra does not work around: Settings › Integration says so under the setting, and the way to
have the icon open Tetra is to unpin File Explorer from the taskbar and pin Tetra instead.

## Folders you have no permission to open

A folder whose permissions refuse your account says so, with **Get access permanently…**, as File
Explorer's "Click Continue to permanently get access to this folder" does. After administrator
approval it adds your account to the folder's permissions with Full control, passed on to its
subfolders and files: the same change File Explorer makes. It stays after Tetra is removed; take it
back in the folder's Properties › Security. Windows' own folders (System Volume Information,
WindowsApps, the Windows folder, and other folders that are both hidden and system) get no button.

**On Linux**, the setting makes Tetra the app that opens folders (`inode/directory`) in your
`mimeapps.list` under `~/.config` (the desktop's own, such as `kde-mimeapps.list`, where it has
one), and lets Tetra answer for the desktop's file manager on the session bus
(`org.freedesktop.FileManager1`), which browsers' "Show in folder" and the desktops' own tools call.
With no Tetra running, the bus starts one for the call, through an activation file under
`~/.local/share/dbus-1/services`. Turning the setting off puts back what was there before. Nothing
outside your home folder changes.

GNOME's Home folder key (Super+E) opens whatever app opens folders, so it opens Tetra with the
setting on. KDE Plasma's Meta+E is a shortcut of Dolphin itself and keeps opening it. To have it
open Tetra: System Settings › Keyboard › Shortcuts, find Dolphin and remove Meta+E from it, then
Add New › Application, choose Tetra, and give it Meta+E.

## Network access

Tetra contacts `github.com/Samek86/Tetra` to check for new versions: at most once a day when
**Settings › About and updates › Update automatically** is on (the default), and when you choose
**Check now**. It downloads update files from GitHub, or through the download route you configure,
and installs them only when the file's minisign signature verifies against the Tetra key built
into the app. The exe and installer are not Authenticode-signed.

Tetra also goes online for the network shares, SFTP, WebDAV and FTP locations you open yourself.

## Removing Tetra

Settings › About and updates › **Remove Tetra from this PC**. It turns off "Open folders in Tetra" and
puts the previous folder handler back, removes the search service if you installed it (Windows asks
for administrator approval for that part), the shortcuts, saved SFTP, WebDAV and FTP passwords (only
targets named `Tetra:`), the jump list, `%LOCALAPPDATA%\Tetra`, `%APPDATA%\Tetra` (unless you tick
"Keep my settings") and finally the exe itself, then shows what it removed. `%APPDATA%\Tetra` and
Tetra's passwords are not touched.

From a terminal or a script: `tetra --uninstall`, with `--keep-settings`, `--quiet` (no dialogs, only
the administrator prompt) or `--dry-run` (only lists what it would remove). Installed with Scoop,
if a `tetra` package exists later? `tetra --uninstall` leaves the exe to it; remove it with
`scoop uninstall tetra`.

Removing Tetra by hand instead? Turn "Open folders in Tetra" off (or run `tetra --restore-explorer`)
**before** deleting the exe, so folders keep opening in File Explorer. Already deleted it and folders
don't open? Run `tetra --restore-explorer` with any copy of Tetra, a portable one too.
