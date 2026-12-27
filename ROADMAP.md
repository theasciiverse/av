# Roadmap

av is at 0.9.10 (2026-10-30): everything planned works on Linux, from the
intro and the welcome screen to playing a title and reading its news. It
has never run on macOS or Windows. 1.0.0 is when everything below is in
and av has had its first public release.

## 0.8.0: built

- [x] The catalog: fetched, cached, refreshed with F5, its schema version
  checked
- [x] One list for catalog and library, with search and the show card;
  installed, updates and wishlisted in the menu row
- [x] The detail pane: the live `.cast` preview, the store page in Markdown,
  the facts, the minimum size and system package warnings
- [x] Install, update and uninstall, every download checked against the
  catalog's sha256; `.tar.gz` and `.zip`; links in `~/.local/bin` and the
  PATH hint
- [x] Launching titles, with a log per title; MUDs in Lera, or telnet
- [x] The downloads pane: a queue, retry, cancel, updates offered and only
  started on a yes
- [x] The shell commands (`install`, `update`, `uninstall`, `play`, `list`,
  `search`, `info`) and tab completion for bash, zsh, fish and PowerShell
- [x] Wishlist, help, ♥ support, session logging
- [x] CI and the release workflow for six targets; licence MIT

## 0.9.0: built

- [x] The welcome screen, shown once and again from help: what av is, the
  PATH check, the note on fonts with Braille and block characters
- [x] The intro: the line growing in from both edges, then the ASCIIVERSE
  lettering
- [x] News: a title's release notes and CHANGELOG in its page
- [x] Tests for install, update and uninstall against a local catalog,
  including a download whose checksum doesn't match

## 0.9.1: built

- [x] A `.deb` for amd64 and arm64 in every release: the Asciiverse desktop
  entry and icon, tab completion for bash, zsh and fish
- [x] The catalog loads in the background while the intro plays, and every
  request gives up on a dead network instead of hanging

## 0.9.2: built

- [x] Font and system package notes only when this machine lacks them,
  the font one with a link to the site
- [x] Starting offline no longer leaves the list on installed titles only

## 0.9.3: built

- [x] Dragging over a title's page copies its text, wrapped lines joined

## 0.9.4: built

- [x] The .deb recommends what av runs and most titles load: fontconfig,
  a font with Braille, xdg-utils, telnet, ALSA and udev

## 0.9.5: built

- [x] The .deb as Debian expects it: a man page (man av), a changelog of
  every version, a copyright file naming each crate in av and its license,
  and md5sums; lintian finds nothing, even when pedantic

## 0.9.6: built

- [x] Play with an update waiting: offline it starts the installed version
  at once; "Update first" updates and then starts the game

## 0.9.7: built

- [x] "Update first" starts the version you have when the update can't be
  had, as when the network is down but the catalog was fresh

## 0.9.8: built

- [x] After the intro, a note when the terminal is smaller than 128x40,
  following a resize as it happens
- [x] av says when a newer av is out and how to update it: in the menu
  row, in help, after a shell command, and when the catalog is too new to
  read
- [x] A log is always kept, and help, the README and the man page say
  where to report a problem
- [x] How to remove av, in the README and the man page

## 0.9.9: built

- [x] A full code review, and its findings fixed: saves are kept through
  uninstall and failed updates, two avs no longer overwrite each other's
  library, a bad preview or catalog entry can't crash av or break the
  catalog, and a stalled download can be cancelled at once
- [x] Titles start from the shell as they do from av, and av leaves other
  programs' files in ~/.local/bin alone
- [x] av comes back after a title even when the terminal is slow to answer
- [x] Help and long notes scroll on small terminals

## 0.9.10: built

- [x] Titles that left the catalog stay in the list, under "No longer in
  the catalog", to play or uninstall
- [x] Searching and drawing the list does far less work each frame

## 0.9.11: built

- [x] A title can keep stderr on the terminal (`stderr = "terminal"` in
  its `[exec]`), for titles that draw there or need it to be a terminal;
  found by hub's smoke test (typespeed, clidle, warp)

## 0.9.12: built

- [x] The Debian package passes newer lintian (Ubuntu 24.04's names the
  static musl binary an error; it is static on purpose), so the release
  run completes
- [x] Clean under Rust 1.99's new clippy checks

## 0.9.13: built

- [x] The buttons beside the preview (wide terminals) answer the mouse:
  their click areas sat on a fixed row and missed whenever the
  description wrapped; found in the first Windows test

## 0.9.14: built

- [x] "F5 refresh" in the menu row, clickable, where the row has room:
  fetching the catalog again was only in F1 help and the list's key line

## 0.9.15: built

- [x] Detail pane buttons one width with room around the label, two cells
  tall where the pane has the rows (always beside the preview, under it
  from about 42 rows); the title amber and bold with a rule under it
- [x] Help and welcome are as tall as their text wraps to: a long log or
  bin path (macOS) made them scroll on a tall terminal
- [x] CI green on macOS and Windows again

## 0.9.16: built

- [x] FRESH! in violet beside a title for 30 days after it came to
  Asciiverse (the catalog's `added`), next to NEW! or OLD!, as on the website

## 0.9.17: built

- [x] Developer is whoever made the game: for our edition of someone else's
  game the catalog names its maker, and "Asciiverse edition" shows as its own
  quieter fact (details pane and `av info`); search finds maker, original and
  edition. Older catalogs read the same way

## 0.9.18: built

- [x] Java titles: where the machine has a suitable Java, `av` takes the
  title's smaller archive without one (the catalog's `java`); asked once per
  install or update, and in any doubt the full archive is taken

## 0.9.19: built

- [x] Java titles: `av` also looks for the native libraries a title needs
  (Arch's headless Java has no sound library), and takes only the first
  `java` on `PATH`, as the titles' launchers do. The catalog's field is
  `java_archive` now, which 0.9.18 does not read

## 0.9.20: built

- [x] Old previews are cleared away: a re-recorded preview is a new file in
  the cache, and the one before it stayed there for good. Showing a title now
  deletes its older previews.

## 1.0.0

- [ ] Run and checked on macOS and Windows, and CI passing on all three
- [ ] The installers' address, `asciiverse.sh/releases/av/latest`, sent on
  to GitHub Releases (a `_redirects` line in `hub`)
- [ ] The first public release, against the real catalog at asciiverse.sh
- [ ] AppImage, then snap and Flatpak

## After 1.0

Not decided yet (see `CLAUDE.md`):

- [ ] Recording your own `.cast` while playing
- [ ] "Write a review" as a link to a pre-filled GitHub Discussion
- [ ] More than one library location
- [ ] Launching movies
- [ ] Paid titles
- [ ] The BSDs, where many of these games were born (left for later,
  2026-10-30). What was found: Rust ships FreeBSD (x86_64, aarch64) and
  NetBSD targets, OpenBSD only through its own ports; the directories
  crate gives BSDs the same XDG folders as Linux; av needs BSD triples in
  catalog::host_targets, and its library and clipboard checks are
  Linux-only. GitHub has no BSD runners, but cross-rs builds from Linux
  and cross-platform-actions/action or vmactions/freebsd-vm test in a BSD
  VM on its Linux runners. Each title would need its own BSD build too
