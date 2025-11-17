# ICARUS Mod Merger

An _extremely fast_ and simple CLI tool for merging ICARUS mods!

[![asciicast](https://asciinema.org/a/zOvivqo1btCCnCVKSSoipVlgF.svg)](https://asciinema.org/a/zOvivqo1btCCnCVKSSoipVlgF)

## Why?

I run Linux, and I got tired with running the ICARUS Mod Manager through Wine or
Proton, it forgetting where the game was installed to, deleting my configs, and
having file operations be extremely slow on my otherwise fast SSD. It's also
_extremely_ slow while merging mods.

So I decided to write my own, and optimize wherever I could, have _actually
useful_ progress bars (to show if there's a deadlock, and to satisfy my ADHD),
and include many other nice things, like direct PAK mod merging instead of
needing to convert the data to an EXMOD file (which takes an extremely long time
for some mods).

## Features

- [x] Extremely fast & parallelized
- [x] Automatic game locating (Steam only)
- [x] Automatic game data extraction
- [x] Automatic EXMOD resolving
- [x] Full support for the plain-text EXMOD format
- [x] Direct PAK merging (no EXMOD conversion involved!)
- [x] Merging of arbitrary JSONs
- [x] External asset handling (uexp, uasset, etc.)
- [x] Automatic installation in the game's mods folder
- [x] Conflict reporting (via warn messages)
- [x] Useful & detailed progress bars (while remaning simple)
- [x] Manual merge ordering
- [x] Support for installing from EXMODZ files
- [x] Ability to download new mods via TUI
- [x] Parallelization of mod preparation and searching
- [ ] Caching in user-specific cache directories
- [ ] Display of already installed mods

## AI

This entire project (including all documentation) was created without the use of
AI! It's a testament to how AI should only be used as a tool, and traditional
human engineering often produces better results. AI should never replace an
engineer - only assist. In this case, it did neither. :P

Why did I add this section? Because I think it's important to be transparent
with your use of AI. Not because of any projects using it - just because of
transparency. :)

## Credit

Massive shoutout to [@Jimk72](https://github.com/Jimk72) for making IMM! It's
really good for this kind of stuff, I just thought I could improve on its system
a bit :)
