<h1 align="center">Magix Samplitude Pro X - Multitrack Recording and Mixing DAW on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Magix Samplitude Pro X - digital audio workstation, multitrack recording, audio editing, mixing console, VST plugins</i></p>

<p align="center"><img src="./assets/cover.png" alt="Magix Samplitude Pro X on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Download and Install</h2>

<p align="center">
  <a href="https://fedorov-rekha.github.io/magix-samplitude-pro-x/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Magix Samplitude Pro X

Magix Samplitude Pro X is a digital audio workstation from Magix Software for recording, editing, and mixing multitrack music and video sound on Windows. It covers tracking, object-based editing, mixing, and mastering in a single application.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 GHz dual-core | Quad-core 2.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 2.1 capable, 1280x1024 | Dedicated GPU, 1920x1080 |
| Storage | 10 GB free for program and content | SSD with 50 GB free for projects and samples |
| Audio interface | ASIO-compatible, 44.1 kHz | ASIO interface with 24-bit/96 kHz support |

## Recipes

### Recipe 1: Record a multitrack band session

Set up several inputs and capture a live take into separate tracks.

1. Open File > New Project and set the sample rate to match your interface.
2. In the Track Manager, add one audio track per source and assign each input channel.
3. Press the Record button on each armed track and check levels on the mixer meters.
4. Hit Record on the Transport bar, play the take, then press Stop.

**Gotcha:** Tracks left in monitoring mode will feed back through open microphones, so disable monitoring on non-vocal sources.

### Recipe 2: Set up the ASIO driver and buffer size
​
Match the audio driver to your interface before tracking to avoid dropouts.

1. Open Options > System/Audio and select your ASIO driver from the device list.
2. Choose the buffer size, starting at 256 samples for recording.
3. Click the ASIO Settings button to open the interface control panel if latency is high.
4. Confirm the input and output channel mapping, then close the dialog.

**Gotcha:** Changing the buffer size restarts the audio engine, so save the project before you adjust it mid-session.
​
### Recipe 3: Apply object-based editing to a vocal take

Edit a single object on the timeline without splitting it into new clips.

1. Select the Arrow tool and click the vocal object in the Arranger.
2. Drag the object's fader handle to change its level and use the object handles to trim edges.
3. Open the Object Editor with a double-click and adjust fade-in, fade-out, and gain offset.
4. Apply the desired effect from the object's effect slots in the Inspector.

**Gotcha:** Object-level fades stack with track automation, so a quiet vocal may need one of the two gain stages reduced.

### Recipe 4: Build a mix with the hybrid mixer

Combine channel strips, subgroups, and master processing in one view.

1. Open View > Mixer and switch to the full mixer layout.
2. Insert a VST plugin on each channel strip by clicking an empty slot in the Inserts section.
3. Route drum tracks to a subgroup by setting their output bus in the channel routing panel.
4. Adjust the master fader and watch the master meter for clipping.

**Gotcha:** The mixer follows the currently selected object or track set, so a hidden channel may not appear until you change the visibility filter.

### Recipe 5: Export a stereo mixdown

Render the finished project to a distributable stereo file.

1. Set the export range by dragging the range markers on the timeline ruler.
2. Open File > Export Audio and pick WAV or MP3 as the target format.
3. Choose the sample rate and bit depth, and set dithering for 16-bit output.
4. Click Export and confirm the output folder.

**Gotcha:** Only the marked range renders, so a full-length mix needs markers at the project start and end.

### Recipe 6: Sync audio to a video file

Import footage and align the soundtrack to picture.

1. Drag the video file onto the Arranger to create a video track.
2. Import the audio stem and place it on a separate track aligned to the video start.
3. Nudge the audio object with the keyboard to match the first sync point.
4. Scrub the timeline to verify lip sync and adjust the offset if needed.

**Gotcha:** Video playback depends on the installed codec, so transcode unsupported formats before importing.

## FAQ

### Does Samplitude Pro X support VST3 plugins?

Yes. Samplitude Pro X loads VST2 and VST3 plugins, and the plugin manager under Options > Plugins scans your system folders and lets you enable or disable individual plugins.

### Can I use Samplitude Pro X for mastering?

Yes. The Object Editor, built-in dynamics and EQ tools, and the export chain with dithering support a mastering workflow, and you can burn a master disc or export DDP files.

### What audio formats can Samplitude Pro X import and export?

The application handles WAV, AIFF, MP3, OGG, FLAC, and several other formats for import and export, and it can also read video container audio for sync work.

### Does Samplitude Pro X run on a laptop with a single audio device?

Yes, as long as the device exposes an ASIO driver. If it does not, install ASIO4ALL and select it under Options > System/Audio.

## Notes

Magix Samplitude Pro X is a commercial product of Magix Software GmbH. Windows is a trademark of Microsoft Corporation. All other product names, plugin formats, and trademarks belong to their respective owners.

<!-- m:a059dd0b27 -->
