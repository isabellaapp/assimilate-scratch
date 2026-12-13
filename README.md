<h1 align="center">Assimilate Scratch - Dailies and Finishing Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Assimilate Scratch - color grading software, dailies workflow, timeline playback, review and finishing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Assimilate Scratch on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Windows Setup Button</h2>

<p align="center">
  <a href="https://isabellaapp.github.io/assimilate-scratch/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Assimilate Scratch

Assimilate Scratch is a dailies and finishing application from Assimilate for Windows post facilities. It centers on real-time color grading and review against timeline playback, letting colorists and DITs conform, grade, and publish deliverables from a single project.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1909 or later) | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD, 2.5 GHz | 8-core or higher, 3.0 GHz+ |
| RAM | 16 GB | 32 GB or more |
| GPU | 4 GB VRAM, OpenCL 1.2 capable | 8 GB+ VRAM, recent NVIDIA or AMD driver |
| Storage | 256 GB SSD for cache and project files | NVMe SSD plus separate media RAID |
| Product specific | Assimilate license dongle or activation | Control surface (Tangent, JL Cooper) for grading |

## Recipes

### Recipe 1: Create a dailies project from camera media
​
Set up a new project and ingest a camera card into a timeline for review.

1. Launch Scratch and choose File > New Project, then pick a project location on your fast SSD.
2. In the Media Browser, navigate to the camera card mount and select the clip folder.
3. Right-click the selection and choose Add to Construct to build a timeline.
4. Set the project color space under Project Settings > Color Management to match the camera.
​
**Gotcha:** If the camera uses a proprietary raw format, confirm the matching codec plugin is installed before ingesting, or clips load as offline.

### Recipe 2: Apply a primary grade to a shot

Balance exposure and color on a single clip during timeline playback.

1. Open the Construct and park the playhead on the target shot.
2. Switch to the Color tab and enable the primary grade layer.
3. Drag the lift, gamma, and gain wheels to correct shadows, midtones, and highlights.
4. Use the scopes panel to check levels, then compare against the ungraded view with the bypass toggle.

**Gotcha:** Grading while the timeline is in a lower-resolution proxy mode can hide clipping, so verify on full-resolution playback before publishing.

### Recipe 3: Sync and review a timeline with a client

Play back a graded sequence for live review and capture notes.

1. Load the Construct and set the viewer to full-screen playback on the reference monitor.
2. Open the Notes panel and enable marker capture during playback.
3. Press the marker key at each comment point and type the note into the marker dialog.
4. Export the marker list as a CSV from the Notes panel for the client.

**Gotcha:** Markers attach to the current clip and timecode, so confirm the timeline uses the expected frame rate before capturing notes.

### Recipe 4: Render a graded deliverable to ProRes

Output a finished shot or sequence to a mezzanine file.

1. Choose File > Render and select the Construct or the specific shots to output.
2. In the Render dialog, pick the ProRes codec, resolution, and destination folder.
3. Set the color space and gamma for the output, then confirm the audio channel mapping.
4. Click Render and monitor progress in the Render Queue panel.

**Gotcha:** ProRes encoding on Windows depends on the installed codec build, so test a short clip first if the preset is missing from the codec list.

### Recipe 5: Build a look and apply it across shots

Save a grade as a look and reuse it on other clips in the timeline.

1. Grade the reference shot in the Color tab.
2. Open the Looks panel and choose Save Look, then name the preset.
3. Select the target clips in the Construct and apply the saved look from the Looks panel.
4. Adjust each shot's offset after applying the look to account for exposure differences.

**Gotcha:** A look saved with a specific input color space will shift when applied to clips in a different space, so check the look's color space setting.

### Recipe 6: Export a still frame for client approval

Grab a graded frame as a reference image.

1. Park the playhead on the approved frame in the Construct.
2. Choose File > Export > Still Frame.
3. Select PNG or DPX, set the resolution and color space, and choose the destination.
4. Confirm the export and verify the file in the destination folder.

**Gotcha:** Still frame exports inherit the viewer's display transform, not the source color space, so set the output transform explicitly in the export dialog.

## FAQ

### Does Scratch support HDR grading on Windows?

Yes, Scratch includes HDR grading with configurable transfer functions and display referred workflows, provided your GPU and reference monitor support the required output.

### Can I control Scratch with a grading panel?

Scratch supports several hardware control surfaces, including Tangent and JL Cooper panels, mapped through the Control Surface settings in Preferences.

### What file formats does Scratch render to?

Scratch renders to common mezzanine and delivery formats including ProRes, DNxHR, DPX, and OpenEXR, with resolution and color space set per render job.

### How does Scratch handle multiple timelines in one project?

Each Construct is a separate timeline within a project, and you can switch between them in the Constructs panel while sharing the same media pool and looks.

## Notes

Assimilate Scratch is a commercial product of Assimilate. Windows is a trademark of Microsoft Corporation. Feature availability and licensing terms are set by Assimilate and may differ between versions and license tiers.

<!-- m:ad1e8d44f5 -->
