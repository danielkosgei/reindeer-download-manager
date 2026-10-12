# Reindeer Download Manager

Reindeer is a **desktop app** for downloading videos and audio. It's a native
window application built with [GPUI](https://github.com/zed-industries/zed), the
UI framework behind the Zed editor. It is not a web app or a browser extension.
Downloads are handled by [yt-dlp](https://github.com/yt-dlp/yt-dlp).

## Features

- Paste one or more links, or copy a link and click **Add**. The link is
  fetched and its formats and qualities are shown before anything downloads.
- Playlists can be added as a group, with each video selectable.
- Choose the format (MP4, MKV, or MP3) and quality (1080p, 720p, 480p, or best)
  for each add.
- Queues: a main queue, and an overnight queue that only runs between set hours.
- Pause, resume, retry, move to the top of the queue, and remove downloads. Removing can also delete
  the file.
- Watch the clipboard and offer to add links you copy.
- Desktop notifications when a download or playlist finishes or fails. They
  can be turned off in Settings.

## Requirements

- Linux. The app uses `xdg-open`, `notify-send`, and `pkill`.
- A Rust toolchain that supports edition 2024.
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) on your `PATH`.
- [ffmpeg](https://ffmpeg.org/) for merging video and audio, and for MP3 output.
- `notify-send` (from libnotify) for desktop notifications. Without it the app
  still works; notifications are skipped.

On Arch Linux:

```sh
sudo pacman -S yt-dlp ffmpeg libnotify
```

## Build and run

```sh
cargo run
```

To build a release binary:

```sh
cargo build --release
./target/release/reindeer
```

## Where things are stored

- Downloads go to `~/Videos/Downloads` by default. You can change this in
  Settings.
- The queue and settings are saved to
  `~/.local/share/video-downloader/state.json`. If `XDG_DATA_HOME` is set, the
  file is under that folder instead.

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

## Credits

Icons are from [Tabler Icons](https://tabler.io/icons), used under the MIT
license.
