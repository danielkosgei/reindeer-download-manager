# Reindeer Download Manager

[![CI](https://github.com/danielkosgei/reindeer-download-manager/actions/workflows/ci.yml/badge.svg)](https://github.com/danielkosgei/reindeer-download-manager/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/danielkosgei/reindeer-download-manager)](https://github.com/danielkosgei/reindeer-download-manager/releases/latest)
![Platform: Linux](https://img.shields.io/badge/platform-Linux-blue)
![Rust edition 2024](https://img.shields.io/badge/rust-edition%202024-orange)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

Reindeer is a **desktop app** for downloading videos and audio. It's a native
window application built with [GPUI](https://github.com/zed-industries/zed), the
UI framework behind the Zed editor. It is not a web app or a browser extension.

## Install

Download the latest `reindeer-*-linux-x86_64.tar.gz` from the
[Releases page](https://github.com/danielkosgei/reindeer-download-manager/releases/latest),
then extract it and run the app:

```sh
tar -xzf reindeer-*-linux-x86_64.tar.gz
cd reindeer-*-linux-x86_64
./reindeer
```

The package includes everything the downloads need, including yt-dlp and
ffmpeg. There is nothing else to install.

## Features

- Paste one or more links, or copy a link and click **Add**. The link is
  fetched and its formats and qualities are shown before anything downloads.
- Playlists can be added as a group, with each video selectable.
- Choose the format (MP4, MKV, or MP3) and quality (1080p, 720p, 480p, or best)
  for each add.
- Queues: a main queue, and an overnight queue that only runs between set hours.
- Pause, resume, retry, move to the top of the queue, and remove downloads.
  Removing can also delete the file.
- Watch the clipboard and offer to add links you copy.
- Desktop notifications when a download or playlist finishes or fails. They can
  be turned off in Settings.

Downloads go to `~/Videos/Downloads` by default. You can change this in Settings.

## Build from source

You need a Rust toolchain that supports edition 2024, plus the graphics and
audio libraries GPUI links against. On Debian or Ubuntu:

```sh
sudo apt-get install libasound2-dev libfontconfig-dev libssl-dev libzstd-dev \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libx11-xcb-dev \
  libvulkan1 libgit2-dev
```

Then:

```sh
cargo run
```

When running from source, reindeer uses `yt-dlp` and `ffmpeg` from your `PATH`.
Release packages ship their own copies, which take priority when present.

To build the release package yourself, pass the paths to a yt-dlp and an ffmpeg
binary:

```sh
scripts/package-linux.sh /path/to/yt-dlp /path/to/ffmpeg
```

This writes `dist/reindeer-<version>-linux-x86_64.tar.gz`.

## Where things are stored

The queue and settings are saved to `~/.local/share/video-downloader/state.json`.
If `XDG_DATA_HOME` is set, the file is under that folder instead.

## Development

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
```

The source is organised by feature: `app/` holds the app state, scheduler, and
actions; `dialogs/` holds the Add and Settings windows; `views/` holds the main
window; `ytdlp/` wraps yt-dlp; `model/` holds saved state and helpers; and `ui/`
holds the theme, widgets, and icons.

Pushes and pull requests run format, clippy, and test checks in CI. Pushing a
`v*` tag builds and publishes the Linux release package.

## License

Reindeer Download Manager is free software, licensed under the GNU General
Public License, version 3 or later. See [LICENSE](LICENSE).

Copyright (C) 2026 Daniel Togey.

## Licenses and credits

Reindeer's bundled third-party components and their licenses are listed in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Icons are from
[Tabler Icons](https://tabler.io/icons), used under the MIT license.
