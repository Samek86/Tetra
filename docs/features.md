# Features

What Tetra does, in more detail than the [README](../README.md). What changed when is in the
[changelog](../CHANGELOG.md), every shortcut in the [keyboard guide](keyboard.md).

*Experimental* features are covered by automated tests and local test servers but not yet widely
used. Feedback in [issues](https://github.com/Samek86/Tetra/issues) is welcome.

## Browse

- Details, List, icons (any size up to 256 px; Ctrl+mouse wheel or a pinch zooms through Details, List, then the icon sizes), columns and Photos views. In Details,
  folders can expand in place, and you can sort by several columns, reorder columns and show link
  targets or picture dimensions. Items can be grouped, and a click on a group's header collapses it.
- The Photos view (Ctrl+Shift+9) lays pictures out in close columns at their own shapes, none
  cropped, with the month on top and the years along the scrollbar. A program's or a shortcut's
  icon fills its tile as a picture does, unless Windows has it only small.
- Each folder remembers its view and sort.
- The Recycle Bin's Sort button sorts it by its own columns, as a folder's does, and it says how
  many of its items it couldn't read, when there are any.
- Tabs you can pin, name or save as workspaces, in the sidebar, on top or in the title bar. A tab
  shows its folder's own icon, as the favorites do, and so do the folders of the sidebar's tree, the
  path bar's lists, the shelf and the name conflict dialog. Desktop, Downloads and the other user folders
  keep their names and icons in the list, path bar and tabs wherever they were moved to. A folder
  renamed through its desktop.ini (read-only or system folders only, as in File Explorer) has that
  name in the tab and path bar once it is open, not only in the list.
  Middle-click or Ctrl+click a folder in the sidebar, on Home or in the address bar to open it in a
  new tab (Ctrl+double-click in the file list); Ctrl+middle-click opens it and switches to it.
  The menu of several selected folders opens each in a tab or a window of its own, up to 8.
  Ctrl+Shift+T reopens a closed tab with its Back and Forward history, each pane of a split tab
  with its own, and a tab moved to another window keeps its history too.
- Split a tab into two panes with one shared preview, synchronized browsing and folder compare. Each
  pane has its own row with Up, its path and its view buttons, so each side keeps its own filter.
  Home opened in one side takes only that side. Two tabs dragged together into a split come apart
  into the same two tabs when you close the split.
- Drag a tab out to give it a window of its own, or drop files on a tab to copy or move them into
  its folder.
- Favorites at the top of the sidebar and on Home, as tiles and a list, or all as a list ("Show
  all as list" on the Favorites heading): add a folder or a tab from its menu, or drag it there. A
  file is added from its menu, a program or a shortcut by dragging it too: a row of the list that
  opens it.
  Drag them to reorder or out to remove them, and rename them without renaming the folder.
  Folders pinned to Quick Access in File Explorer show up in the list too. Their menus (and the
  drives' and places') open a folder in a tab, a window or a split pane, and
  paste into it. A folder of the tree is cut, renamed and deleted from its menu too, as in the file
  list.
- A Home page with your favorites, recent files, drives (coming and going as they are plugged in, or mounted by a program) and network locations, each with its own
  right-click menu (drives get eject, Format, Disk Cleanup and Properties).
- Spring-loaded folders, and a shelf for collecting files from different folders.
- One window by default. Ctrl+N, Open in new window, the jump list, `--new-window` and folders
  from other apps, Win+E and starting Tetra again add a tab to the window you used last and bring
  it forward. Only a window on the
  virtual desktop you are on is used: with none there, a new window opens on it. Turn on "Allow multiple windows" in Settings for a window each.
- New windows open to the last session unless you chose otherwise. An older settings file that
  still says home, the previous default, is switched to the last session once; a choice after that
  stays. Tabs, pane layout, the active tab and pane, tab color and lock, and each pane's view
  come back. With one window allowed, every
  window of that session comes back as tabs of one window. A window you close while others stay
  open isn't kept. A folder that is gone opens its nearest parent, or Home.
- Opening folders and moving windows write nothing to the disk: the tabs, window places, recent
  folders and the network shares opened lately (the one used last first) are saved (in
  `session.json`, beside the settings) when you switch away from Tetra, close a window, quit,
  or the PC sleeps or shuts down, and only when they changed. They aren't part of a settings
  backup.
- The › before the drive in the path bar jumps to Home, Documents, any drive or a network share you
  opened; the ⌄ at its end lists the folders you visited last.
- Swipe with two fingers on a touchpad to go back and forward, pinch to size the icons.
- "New folder" stays in the toolbar while items are selected.
- On a touch screen a finger scrolls the file list the way it can scroll; swiped across that way,
  it selects the items it passes, and swiping on selected items drags them, to other programs too.
- "Paste shortcut" in the menu of a folder's empty space, while files are on the clipboard, makes
  a shortcut to each of them there.

## Arrange the window

- The layout editor, the pen beside Refresh: drag the pane bar's buttons and the sidebar's sections
  where you want them and hide what you don't use. It works from the keyboard too, and Reset all puts
  everything back.
- The sidebar can be made wider by dragging its edge and collapses to a column of icons (Ctrl+B),
  which can open over the content when you rest the pointer on it, or only at the window's left
  edge (off by default); where the
  Network section is in the column, its places are there too, the shares and saved locations with
  the first two letters of their names under the icon. Its sections
  collapse with a click on their heading, and the folder tree follows the folder you're in (also when it is a favorite, which stays the marked row, or on a mapped drive under Network).
- Light, dark and dark gray themes, accent colors, and a background tint or image.
- Interface scale from 80% to 150%, on top of Windows' own scale.
- A command palette (Ctrl+Shift+P) for every command, and shortcuts you can change: as many keys for
  a command as you like. "Invert selection" is one of them, without a key until you give it one.

## Preview

- A resizable preview pane and Quick Look (Space) for images (SVG too), camera raw files, PDF, Word,
  Excel and PowerPoint, text and code with syntax highlighting, Markdown, archives, `.gz` files and
  folders. Quick Look also plays videos and audio files.
- The details under the preview stand beside their labels, or under them where the pane is too
  narrow for both (long labels, as in German or Russian).
- Camera raw files (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 and more) show the preview they carry,
  with the camera and exposure, without any raw codec installed.
- Text in a preview can be selected and copied, including PDF, which can also be searched. In
  Quick Look the Select all key takes all of the text shown.
- Videos show a frame, PDFs their first page and EPUB books their cover as their thumbnail.
- Quick Look zooms text, documents and PDF pages (Ctrl+wheel), and Space can go to another preview
  program, such as QuickLook, instead.

## Search

- As you type, in this folder, its subfolders or the whole computer, with fuzzy matching and filters
  for type, size and date ([search syntax](search.md)). Network drives are added automatically,
  except WebDAV ones (a SharePoint library), which only join when you add them by hand.
- Search inside files, including PDF and Office documents, in a folder and its subfolders.
- A search of a folder's subfolders goes through every item below it however many there are, and
  lets go of the memory it used as soon as you leave the search.
- Results can be renamed in place, several at once too. A renamed one stays listed until you search
  for something else, also when its new name no longer matches.
- A tab keeps its search, each side of a split tab its own: the text, the filters and where it
  searches come back with the last tabs, with a saved workspace and with a reopened tab. Only these
  are saved, never the results: the search runs again when the tab is first shown, and a tab in the
  background starts nothing. When the tab's folder can't be opened, the page says so and the search
  waits for it; when the folder searched is gone, isn't connected or can't be read, the list says
  that rather than that nothing matches.
- Files and folders you open often come first in whole-computer results.

## Tags

- Files and folders can have any number of tags, each with a name and a color. Put them on from the
  menu's "Tags" (type to find one or make it), by dragging a tag onto an item or items onto a tag,
  or take a tag along (double-click it, or its brush) and click item after item; Space does it from
  the keyboard, Esc ends it, and it is one step to undo.
- Every view shows a small bookmark for each beside the name, or the names themselves if you like.
- The list of tags at the right end of the status row counts the items below the folder shown.
  Pointing at a tag lights what has it, fades the rest, says on each folder how many are inside, and
  marks the places along the scrollbar; a click keeps it so while you go from folder to folder, and
  "List all" finds them.
- Tags go along with what Tetra renames, moves, copies, deletes and brings back. They are also kept
  with the file itself on NTFS drives and Linux file systems that can, without changing its date, so
  a file moved by another program is found again. Not in files of sync folders or online-only files:
  there they are kept in Tetra's own list alone.
- Not in archives or on phones. Turn the feature off by right-clicking the status row or in Settings
  › Browsing: nothing is lost.

## Files

- Copy and move through the Windows shell engine with progress, undo and redo. Jobs on the same drive
  queue up and can be paused, with optional verify after copy or hand-off to another copy program
  such as TeraCopy (experimental). Many small files between local SSDs are copied several at a time,
  much faster than one by one. Folders with paths longer than 260 characters, which the Windows
  engine can't copy, are copied by Tetra itself to any drive.
- Big folders go to the Recycle Bin at once on local drives, since Windows doesn't check every file
  first. Restore works as usual, and anything Tetra can't vouch for (network drives, OneDrive, files
  in use, policies) is left to Windows. It can be turned off in Settings. Loose files take a few
  milliseconds each, still two to six times faster than Windows.
- When some of what you delete doesn't fit the Recycle Bin, Tetra asks before anything moves;
  Cancel leaves everything where it is.
- Files dropped on a shortcut to a folder go into that folder, as in File Explorer; on a program or a
  shortcut to one they open with it.
- Batch rename, "Move to new folder", and a move/copy/shortcut menu when you drag with the right mouse
  button or drop with Alt held.
- Files dragged in from FTP and SFTP programs that download them themselves once they know where
  they were let go are downloaded into that folder, as in File Explorer.
- A mail attachment or other file dragged out of a web page is saved as the file the browser
  downloads, with its name and its mark of the web, not as a link, as in File Explorer.
- Pasting a picture or text makes a new file of it.
- A Properties window of its own (Alt+Enter): sizes, where a folder's space goes, attributes, the app
  a file opens with, SHA-256 and unblocking downloaded files. Windows' own is one click away. A whole
  drive is counted in seconds, from the search index or, with the search service, from the drive's
  file table the way WizTree does.

## Places

- Network shares that fail fast when a server is offline and show the last known contents;
  `\\server` lists its shares. SFTP, WebDAV and FTP locations (experimental; plain http and FTP
  only after you allow the unencrypted connection for that location; FTP is plain FTP, passive
  mode, with names in UTF-8 or GBK, no FTPS yet; servers that need no sign-in and servers that
  answer oddly about an item that is not there are read by the standard replies). An address typed with its password
  (`ftp://user:password@host`) signs in with it for the session, as File Explorer does, without
  the password showing anywhere. Mapped drives and network places can get names of their own,
  kept in Tetra only.
- Network shares and mapped drives get thumbnails too (Settings › Browsing, "Thumbnails on network
  locations"), read one file at a time from a server and only for what is on screen. Programs
  there show their own icons; shortcuts keep the plain one.
- OneDrive and other cloud folders with sync status. Previews never download online-only files.
- Phones, e-book readers, cameras and other devices connected by USB show under This PC: browse
  them, open files, copy and move to and from them, and rename, delete (for good, after asking) and
  make folders on them, as far as each device allows. What a device can't do (an iPhone or camera
  that is read-only, a locked card) isn't offered, and a copy that doesn't fit is refused before it
  starts. A file cut off partway is removed from the device, or named when it can't be.
- A network drive Windows remembers but hasn't connected (after a restart, or away from its network)
  is listed as File Explorer lists it, in the sidebar, on Home and in the path bar's list: with a
  cross on its icon and the words "Not connected", which screen readers read out. Opening or
  expanding it connects it, and says why when that fails. Listing asks no server, only Windows'
  own record, and follows when File Explorer, a VPN or another program connects, disconnects or
  removes a drive. Disconnect in its menu removes it for good, also while it isn't connected.
- A drive Windows can't read (an unformatted or damaged stick) is listed like File Explorer lists
  it; opening it says why, with Try again and Format (Windows' own dialog). A card reader with no
  card in it stays hidden, as File Explorer hides empty drives by default.
- Archives open as folders, with their own place in the path bar, tabs, history and favorites. A
  double click goes in unless another program is the default for the type (Settings › Browsing has
  it always go in); "Open as a folder" in the
  menu always does. `tetra.exe pack.zip`, a path through an archive, and an archive another program
  opens as a folder (with "Open folders in Tetra" on) lead into it too. A zip shows compressed size
  and ratio as columns, and what needs a password has a lock. Properties shows what the archive
  says of an item, and "Extract" in the toolbar and the background menu extracts all of it.
- Out of an archive, files open, copy, drag to folders and other programs, compress and preview
  like any others. Programs get a copy, so changes aren't saved back. A password is asked for once,
  when something is taken out or the archive hides its names, and kept until Tetra quits.
- A zip can be changed like a folder: paste into it, drop files in it or on its icon (in a list or
  among the sidebar's favorites), cut or move items out (dragged into another program they are
  always copied, as from a server; cut and paste moves them there), rename, delete (for good, after asking), make folders and files, and undo all but a
  deletion or a replaced file, as long as nothing else changed the zip. Tetra writes the new zip
  beside the old one, reads it back and only then puts it in its place, so a full disk, a cancel or
  a crash leaves the old one whole; what isn't touched is copied as it is, without compressing it
  again. What goes into a zip with a password gets the same password. Other formats, split or
  signed zips and archives in archives say why they can't be changed, and don't offer it.
- Archives: preview and extract zip and 7z (password-protected ones too), tar (.gz, .xz, .bz2, .zst)
  and RAR, compress to zip. Files out of a downloaded archive keep its mark of the web, as in
  File Explorer, whichever way they come out. RAR and the xz / bzip2 / zstd tars need Windows 11 (they use the
  libarchive built into it; 23H2 and later reads them all). The format is told by the file's first
  bytes, the extension only when they say nothing, so a compressed tar called `.tar` opens too.
  Where only administrators may write, compressing, extracting, and copying or moving out of an
  archive ask for permission before they start; the archive itself is read and written without
  it, and only the result is put in place with it. A move takes out of the archive only what got
  there. Extracting into the folder itself asks about files whose names are taken there (Keep
  both, Replace, Skip), as a copy does; the rest comes out without asking.

## Windows

- Arke's windows are made without the system menu style, so tools that extend the window frame
  into the client area can't draw Windows' own caption buttons over Arke's. The system menu itself
  (Restore, Move, Size, Minimize, Maximize, Close) still opens with Alt+Space, a right click on the
  title bar and Shift+right-click on the taskbar button; Arke shows it.
- A context menu of its own, with the full Windows menu under "More options" or, if you like, in the
  main menu. Windows commands you pin (Git Bash, Windows Terminal, VS Code, 7-Zip, NanaZip...) show as
  soon as the menu opens, and Shift+right-click adds the extended ones, as in File Explorer. Where two programs name a command alike, pinning one
  leaves the other in the menu. While a menu is open the keyboard is its own, as in
  Windows: shortcuts such as F2, Delete or Ctrl+V do nothing until it closes.
- Optionally (experimental) open folders in Tetra instead of File Explorer (folders and drives opened
  from other apps included). File
  A picture opened in Photos or Windows Photo Viewer, with a double-click or from "Open with", steps
  through its folder in Tetra's sort order, as from File Explorer.
  Explorer you start yourself (Win+E, the taskbar, Start) stays File Explorer unless you also turn on
  "Win+E opens Tetra too". See
  [what it changes](system-changes.md#open-folders-in-arke).
- Launchers and scripts (Listary, ALTRun, AutoHotkey, PowerShell) can read Tetra's windows, tabs and
  selection, search the whole computer and open folders through one JSON interface
  ([integration](integration.md)).
- Updates download quietly in the background and install the next time Tetra restarts, never while
  files are being copied and never over a metered connection. One that can't be installed leaves the
  version you have in place, also when a security program takes the new version away. When Tetra's
  folder can only be changed with administrator approval, the update waits for "Update as
  administrator".
- Quiet when idle: nothing on screen changing means nothing redrawn, minimized included. Folder sizes,
  indexing and the search service run at low priority in Windows' efficiency mode, and with only the
  tray icon left Tetra frees its caches. When Windows runs short of memory, Tetra drops the
  caches of what is not on screen (what a visible window shows stays) and minimized windows give
  back their graphics memory until you restore them. A folder's size is worked out again only
  after something
  inside it changed, and on a hard disk folder sizes and thumbnails read one at a time.
- File operations show their progress on Tetra's taskbar button, yellow while one waits for your
  answer. One that took more than 10 seconds ends with a Windows notification while you are in
  another program.
- Taskbar jump list, safe USB eject, system tray, settings backup. x64 and ARM64 builds, both tested
  on real hardware.

## Accessibility

Tetra works with Windows screen readers through UI Automation, the interface Narrator and NVDA use;
JAWS should work too. It has been checked with NVDA and with UI Automation tools. Feedback from people
who use a screen reader every day is very welcome, other screen readers included.

What works, from the keyboard and with a screen reader: the file list, the sidebar, tabs, the path
bar, the toolbar, search, Settings, menus and the Properties window. F6 and Shift+F6 move between the
areas. Some dialogs haven't been checked yet. If something can't be reached or isn't announced, please
[open an issue](https://github.com/Samek86/Tetra/issues) and mention your screen reader and its
version.
