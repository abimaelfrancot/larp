# `LARP_RPF_PATCH`: serve chosen archive reads from replacement files (fork feature)

Set `LARP_RPF_PATCH` to the path of a manifest file and larp answers the reads it names from your files instead of
the game's archive. Nothing on disk is touched, so a car (or any resource) needs no rebuilt archive and a pack is
switched off by unsetting the variable. Off when unset.

Each manifest line (not empty, not starting with `#`) is tab-separated:

```
<file name suffix>\t<offset in hex>\t<size in bytes>\t<replacement file>
levels.rpf	0x1139f54010	393216	car\elegy_hi_cpu0_r34.bin
```

- A read of a file whose name ends with the suffix, at that offset, that produces that many bytes (a plain read's
  source size, a compressed read's decoded size) is answered with the replacement file's bytes as they are.
- A relative replacement path is taken from the manifest's own folder, so a pack folder works wherever it is unpacked.
- A replacement of the wrong size is ignored (the archive's bytes are read) and logged as a warning.
- The offsets are those of the game's own archive: do not combine a pack with a rebuilt `mods\rpf\levels.rpf`.

Several packs run together when they replace different host cars: list them separated by `;`
(`LARP_RPF_PATCH=C:\VIda\cars\VIda-R34;C:\VIda\cars\VIda-RAV4`). A folder means its `patches.txt`. When two packs
name the same read, the first one listed keeps it and the log warns.

Without the variable, `larp.exe` reads `car =` from the package's `options.ini` (the folder above `bin\larp.exe`),
so the stock launcher of any larp package works and an update loses nothing:

```ini
car = cars\VIda-R34, cars\VIda-RAV4
```

`;` starts a comment in `options.ini`, so packs there are separated by `,`. A relative pack is taken from the
package's folder; `car = off` or no line is no pack. The launcher prints `skipped, not an option of this version`
for the line, which is harmless: `larp.exe` reads it itself. The log names the packs
(`LARP_RPF_PATCH: car packs from options.ini`).

Known packs (built from your own copies; none is in this repo):

| pack | host | where |
|---|---|---|
| `cars\VIda-R34` | '90 Elegy | VIda-R34 release zip (github.com/Zelbrad/VIda-R34) |
| `cars\VIda-RAV4` | Karin Allander | built with `tools/rav4` in VIda-R34 (`extract.py`, `run.py`, `make_pack.py`) |

The code is `crates/larp-hle/src/modules/dstorage/rpf_patch.rs`, with three small hooks in `dstorage.rs`.
