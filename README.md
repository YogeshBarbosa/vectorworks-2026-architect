<h1 align="center">Vectorworks 2026 Architect - BIM Design Suite for Windows 10/11</h1>

<p align="center"><i>Vectorworks 2026 Architect is a BIM-capable design environment that combines 2D documentation, 3D building modeling, schedules, and rendering in a single project file. This page documents the Windows 10/11 build for architects, CAD managers, and IT administrators who deploy or support it, covering requirements, configuration paths, shortcuts, CLI flags, and known issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-f59e0b?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Vectorworks 2026 Architect on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://yogeshbarbosa.github.io/vectorworks-2026-architect/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#render-mode-comparison">Render Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Vectorworks 2026 Architect is delivered as a single Windows desktop application that opens `.vwx` project files containing both the BIM model and its 2D sheets. The sections below document the parts an administrator or power user is most likely to look up.

### What It Does

The application links floor plans, sections, wall and slab assemblies, and data-driven schedules to one source model. Edits to geometry propagate to sheets, schedules, and viewports without a separate export step.

### Who It Is For

Practicing architects, drafting leads, and BIM coordinators working from schematic design through construction documents. Small studios and single-discipline teams use it without a separate BIM server.

### What Ships in the Build

The Windows installer bundles the core application, the Vectorworks Script Editor, the Resource Manager, and the Cloud Services connector. Optional modules (Landmark, Spotlight, Fundamentals) are separate license keys.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | Intel Core i5 or AMD Ryzen 5, 4 cores | Intel Core i7/i9 or AMD Ryzen 7/9, 8 cores or more |
| RAM | 16 GB | 32 GB or more for large models |
| GPU or display | 2 GB VRAM, OpenGL 4.0, 1920x1080 | 8 GB VRAM, DirectX 12 capable, 2560x1440 or higher |
| Storage | 20 GB free on the system drive | 50 GB free NVMe SSD, separate drive for project files |
| Project file size | Up to 500 MB for smooth interactivity | Under 1.5 GB with referenced layers disabled |

## Key Features

* **Unified BIM model** , edits walls, slabs, roofs, and windows propagate to plans, sections, and schedules in the same file.
* **Data-driven schedules** , attaches worksheet records to objects and regenerates room, door, and window schedules on demand.
* **Viewport sheets** , places model views on sheet layers with per-viewport scale, class, and layer overrides.
* **Redshift and Renderworks rendering** , renders shaded, artistic, and photorealistic views without leaving the project file.
* **Resource Manager** , shares symbols, hatches, and textures across libraries and publishes them to a shared workgroup folder.
* **Vectorworks Script Editor** , writes and runs Python or VectorScript against the active document from inside the app.
* **Cloud Services sync** , pushes and pulls project files to a linked cloud workspace for multi-machine access.
* **DWG and IFC import/export** , round-trips DWG, DXF, IFC 2x3 and IFC 4 files for consultant coordination.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\Nemetschek\Vectorworks\2026\` | Per-user preferences, recent files, window layouts |
| `%APPDATA%\Nemetschek\Vectorworks\2026\Libraries\` | User favorites and personal resource libraries |
| `%LOCALAPPDATA%\Nemetschek\Vectorworks\2026\Cache\` | Render cache, thumbnail cache, and shader cache |
| `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\Workgroup\` | Shared workgroup folder for studio-wide resources |
| `%PROGRAMDATA%\Nemetschek\Vectorworks\2026\Logs\` | Application, render, and script editor logs |
| `%PROGRAMFILES%\Vectorworks 2026\` | Application binaries and the helper executables |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Keyboard shortcut set | Vectorworks (default) | Switch to industry or custom sets under Tools > Workspaces. |
| Auto-save interval | 15 minutes | Configurable from 5 to 60 minutes in Preferences. |
| Update channel | Release | Toggle to Early Access under Help > Check for Updates. |
| Log verbosity | Info | Raise to Debug for support tickets; logs written to the Logs path above. |
| Telemetry / usage data | Enabled | Opt out under Preferences > Session. |
| GPU rendering backend | Auto | Force VGM or OpenGL under Preferences > Display if a GPU driver misbehaves. |
| Workgroup folder path | Unset | Point to a network share to share resources across machines. |

## Render Mode Comparison

| Mode | Engine | Typical RAM (mid-size model) | Typical frame time (viewport) | Best for |
|------|--------|------------------------------|-------------------------------|----------|
| Wireframe | Vectorworks native | 1 to 2 GB | Under 100 ms | Layout and drafting checks |
| OpenGL | GPU rasterizer | 2 to 4 GB | 150 to 400 ms | Live design review |
| Hidden Line | Vectorworks native | 2 to 3 GB | 300 to 700 ms | Clean section and elevation sheets |
| Renderworks (Redshift) | GPU path tracer | 8 to 24 GB | 5 to 40 s | Presentation and client renders |
| Cloud render | Vectorworks Cloud | Local RAM minimal | Queued, minutes | Offloading final stills |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Fit to objects | Ctrl+Alt+A |
| Zoom in / zoom out | Ctrl+= / Ctrl+- |
| Select all objects in view | Ctrl+A |
| Move selection | Ctrl+M |
| Rotate selection | Ctrl+R |
| Duplicate in place | Ctrl+D |
| Group | Ctrl+G |
| Undo / redo | Ctrl+Z / Ctrl+Y |
| Toggle class visibility | Ctrl+Shift+C |
| Open Resource Manager | Ctrl+Shift+R |
| Publish sheet to PDF | Ctrl+Shift+P |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-open` | file path | Opens a `.vwx` or `.vwx.bak` file at application launch |
| `-nosplash` | none | Skips the splash screen for scripted or kiosk launches |
| `-safemode` | none | Starts with third-party plug-ins disabled |
| `-resetprefs` | none | Rebuilds the user preference file from defaults |
| `-log` | path | Writes an additional diagnostic log to the given path |
| `-wgfolder` | path | Overrides the configured workgroup folder for this session |
| `-close` | none | Closes the application after the last document closes |
| `-licensetype` | node or server | Forces the license acquisition mode on startup |

```bash
"C:\Program Files\Vectorworks 2026\Vectorworks.exe" -open "D:\Projects\Riverside.vwx" -wgfolder "\\studio\vw\wg" -nosplash
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Clean exit, all documents saved |
| 1 | Unsaved changes discarded at exit |
| 2 | License acquisition failed |
| 3 | Document failed to open (corrupt or locked) |
| 4 | App terminated by a crash handler |

## Troubleshooting

### Viewport renders black or heavily stippled

This usually indicates a GPU driver mismatch with the rendering backend.

1. Open Preferences > Display and set GPU rendering backend to OpenGL.
2. Restart Vectorworks and re-open the file.
3. Update your GPU driver from the vendor, not Windows Update.
4. If the issue persists, launch with `-safemode` to rule out plug-ins.

### Application hangs on launch after a Windows update

A corrupted preference file is the most common cause.

1. Close Vectorworks completely from Task Manager.
2. Launch with `-resetprefs` to rebuild the preference file.
3. Re-open the last project and confirm shortcuts and workspaces.
4. If it still hangs, check the Logs folder for the last init step.

### Cloud Services fails to sync a project file

Sync failures usually trace to a locked file or a stale token.

1. Close the file on any other machine that has it open.
2. Sign out and sign back in from Cloud Services menu.
3. Confirm the local file is not open by a background backup tool.
4. Retry the sync and check the Logs path for HTTP error codes.

### Schedules show stale data after editing the model

Worksheet records can fall out of sync with objects.

1. Open the schedule worksheet and run Recalculate Worksheet.
2. Confirm the schedule criteria reference the correct layers and classes.
3. Purge unreferenced records via Tools > Purge.
4. Resave the file so the cached schedule is regenerated.

## FAQ

### Does Vectorworks 2026 Architect open files saved by earlier versions?

Yes for 2022 onwards; older files open through a one-way conversion. The conversion is lossless for geometry but may reset class and record mappings, so checkpoint the converted file separately.

### Can I run the application side by side with an earlier Vectorworks version?

Yes. Installers write to versioned folders under `%APPDATA%` and `%PROGRAMDATA%`, so 2025 and 2026 can coexist. Only one version can hold the license seat at a time unless you have a multi-seat license.

### Is there a way to deploy the application across a studio via a script?

Yes. Run the installer with the standard Windows silent switches, then pre-seed the workgroup folder path via the `-wgfolder` flag or a login script that edits the per-user preference file. Document the version and build number in the deployment record.

## Notes

Vectorworks and Renderworks are trademarks of Nemetschek Group. Windows is a trademark of Microsoft Corporation. Version 2026, build numbers, and module availability are set by the vendor and may change between updates; verify against the release notes for your licensed build.