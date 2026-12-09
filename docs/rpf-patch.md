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

`launch.ps1` of the package sets it from `car = <folder or patches.txt>` in `options.ini`.

The code is `crates/larp-hle/src/modules/dstorage/rpf_patch.rs`, with three small hooks in `dstorage.rs`.
