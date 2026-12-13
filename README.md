<h1 align="center">Casparcg - Broadcast Graphics Playout Server on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><i>Casparcg - broadcast graphics playout, HTML templates, live video server, CG control</i></p>

<p align="center"><img src="./assets/cover.png" alt="Casparcg on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Install Now</h2>

<p align="center">
  <a href="https://grigorybutler.github.io/casparcg/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Casparcg

CasparCG is an open source broadcast graphics and video playout server maintained by the CasparCG community. It plays out real-time HTML and Flash templates, video clips, and live feeds to SDI or streaming outputs, and is driven by a control client such as the bundled CasparCG Client.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD | 8-core or better |
| RAM | 8 GB | 16 GB or more |
| GPU / network | DirectX 11 capable GPU | Dedicated GPU with SDI or NDI output card |
| Storage | SSD with 50 GB free | NVMe SSD with 500 GB free for media |
| Output | Desktop or file output | DeckLink or AJA card for SDI playout |

## Recipes

### Recipe 1: Add an HTML template to a running server

Load a graphic template into a channel and keep it ready for playout.

1. Put your template folder with its `.html` file and assets into the `template` folder of the CasparCG server directory.
2. In CasparCG Client, add an item and choose `HTML` as the template type.
3. Point the template path at `template/your-folder/index.html` and set a layer number.
4. Press `F5` or the Play button to preview the build before going live.

**Gotcha:** Templates load from the server's `template` folder, not an absolute path, so keep the relative path in the client item.

### Recipe 2: Play out a video clip to a channel
​
Send a clip to air on a specific layer with correct formatting.

1. Add your clip to the `media` folder, using MP4 or MOV with a supported codec.
2. In the Client, create a `Movie` item and select the file from the media pull-down.
3. Assign the layer and channel, then set the transition (cut or mix with duration).
4. Trigger the item and confirm it appears on the program output monitor.

**Gotcha:** Files must be fully copied into `media` before playout; the server scans the folder and will not see clips dropped in mid-run until a rescan.

### Recipe 3: Control graphics over the network with AMCP

Drive layers from a script or third-party controller using the AMCP protocol.

1. Enable the AMCP port in the server config, default `5250`.
2. Connect with a TCP client such as `netcat` or your automation system.
3. Send `CG 1-20 ADD 1 "lower-third" 1` to load and play a template on layer 20.
4. Send `CG 1-20 STOP 1` and `CG 1-20 REMOVE 1` to control it later.

**Gotcha:** Layer numbering is one-based on the wire, and a command must end with a carriage return and newline or the server will wait.

### Recipe 4: Set up NDI output for a streaming workflow

Route program video to OBS or a streaming encoder without a capture card.

1. Install the NDI runtime on the CasparCG host machine.
2. In the server config, confirm `ndi` is enabled as a consumer.
3. Add an `NDI` consumer pointing at your channel, for example `ADD 1 NDI "CASPAR-OUT"`.
4. In OBS, add an NDI source and select the published name.

**Gotcha:** NDI uses network bandwidth heavily; run the consumer and receiver on the same subnet or latency will spike.

### Recipe 5: Build a rundown for a live show

Chain clips, graphics, and commands into a timed playlist.

1. In CasparCG Client, create a new rundown and add items in playout order.
2. For each item set the transition, layer, and channel properties.
3. Use `Wait` items to hold timing between graphics and clips.
4. Save the rundown as a `.ccg` file and press Play to run the show.

**Gotcha:** A `Wait` with no duration blocks the whole rundown, so set every wait to a finite time before going on air.

### Recipe 6: Log and troubleshoot server output

Find out why a template or clip failed to play.

1. Open the server console window and watch the log lines as you trigger items.
2. Raise the log level to `debug` in the config to see template load details.
3. Check the `log` folder for the rotating log files from the current session.
4. Search for `ERROR` and `not found` lines to identify missing files or codec failures.

**Gotcha:** Rebuilding the server resets the log level, so set it in the config file, not just at the console prompt.

## FAQ
​
### How do I add a new template format to CasparCG?

Add a `template` subfolder with the matching HTML entry file, then reference it by relative path from the Client or AMCP command.

### Can CasparCG output to more than one screen or card at once?

Yes, a channel can have multiple consumers, such as a screen window, a DeckLink card, and NDI, added independently in the config.

### How do I change the resolution or frame rate of a channel?

Edit the `video-mode` for the channel in the server config, for example `1080p5000`, then restart the server so the output reinitializes.

### Why is my HTML template blank on air?

Check the template path, confirm the asset files are inside the template folder, and watch the console log for load errors after you trigger it.

## Notes

CasparCG is an open source project maintained by the CasparCG community. Windows, DeckLink, AJA, and NDI are trademarks of their respective owners. Refer to the official project documentation for version-specific behavior and licensing.

<!-- m:a42ac74e6f -->
