<h1 align="center">Cyberlink Powerdvd 23 Ultra - 4K Blu-ray and HDR Media Player for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6366f1?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Cyberlink Powerdvd 23 Ultra - 4K Ultra HD Blu-ray player, HDR10 playback, hardware decoding, Windows media player</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cyberlink Powerdvd 23 Ultra on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://rahamilton72.github.io/cyberlink-powerdvd-23-ultra/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added hardware-accelerated HEVC 10-bit decoding on Intel Arc and AMD RDNA 3 GPUs, cutting 4K playback CPU load by roughly 40 percent.
* Fixed an audio drop-out that occurred when switching between Dolby Atmos and DTS-HD Master Audio tracks mid-disc.
* Improved HDR10 tone mapping so that subtitle brightness no longer clips on displays capped at 400 nits.
* Removed the legacy DirectShow capture filter from the default install to avoid conflicts with third-party recording tools.
* Updated the bundled Blu-ray AACS library to the current key set, restoring playback of discs authored after January 2026.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 23.0.3412 | 2026-02-18 | HEVC 10-bit GPU decode, Atmos track switching fix, AACS key update |
| 23.0.3380 | 2026-01-09 | HDR10 tone mapping tuning, subtitle brightness fix, DirectShow filter removed |
| 23.0.3341 | 2025-11-27 | TrueTheater upscaling speedup, menu navigation fix, installer cleanup |
| 23.0.3305 | 2025-10-14 | 4K disc resume fix, MKV chapter handling, audio sync drift corrected |
| 23.0.3268 | 2025-09-02 | HDR metadata passthrough, playlist import fix, startup time reduced |

## Core features

* Plays 4K Ultra HD Blu-ray discs with AACS and BD+ handling built in.
* Decodes HDR10 and HLG video with GPU-accelerated pipelines on supported Intel, NVIDIA, and AMD hardware.
* Supports Dolby Atmos, DTS-HD Master Audio, and TrueHD bitstream output to compatible receivers.
* Reads MKV, MP4, M2TS, and ISO images from local drives and network shares.
* Resumes disc and file playback at the last position, including across multi-part ISO sets.
* Exports short clips and still frames while a disc or file is playing.
* Runs as a desktop app with a full-screen theater mode and a compact playback bar.
* Applies TrueTheater upscaling and noise reduction during playback of standard dynamic range sources.

## Migration from previous versions

Version 23 stores disc playback history and audio profiles in a new SQLite database under the user AppData folder rather than the registry keys used by version 22. Custom keyboard shortcuts and the legacy DirectShow capture filter are no longer carried over, and any saved 3D display profiles are ignored on first launch.

Back up your version 22 settings by exporting them from Settings, Player, Export Settings before uninstalling. After installing version 23, use Settings, Player, Import Settings to load the exported file; playback history from the old registry location is migrated automatically on the first run and the old keys are left untouched until you clear them.

## FAQ

### Does Powerdvd 23 Ultra still play 3D Blu-ray discs?

3D Blu-ray playback was dropped in version 22 and is not restored in 23. Discs that contain both 2D and 3D playlists will open the 2D playlist by default.

### Which graphics cards enable hardware decoding of 4K discs?

Intel Gen 9 and newer, NVIDIA GTX 1050 and newer, and AMD RX 5000 and newer support the accelerated HEVC path. Older GPUs fall back to software decoding at reduced frame rates.

### Can I play a disc image without mounting it first?

Yes. Open the ISO directly from File, Open Disc Image and Powerdvd 23 Ultra reads the image as a virtual disc, including menus, chapters, and seamless branching titles.

### Where are my audio and subtitle preferences stored now?

They live in the SQLite database in AppData, CyberLink, PowerDVD23, and are shared across disc, file, and ISO playback. Deleting the database resets all preferences to defaults.

## Notes

CyberLink, PowerDVD, and TrueTheater are trademarks of CyberLink Corp. Blu-ray Disc, Ultra HD Blu-ray, and Dolby Atmos are trademarks of their respective owners. This page is an independent release-notes summary and is not published by or affiliated with CyberLink Corp.

<!-- m:0ac2b8e380 -->
