# notification-volume

A [Sunbird](https://github.com/sunbird-tools/sunbird) plugin that lets you turn Discord's own sounds down (message notifications, joins, mutes and the other in-app sounds) without touching voice, video or your system volume. Ported from Equicord's NotificationVolume.

Pick a volume from 0% (muted) to 100% (unchanged) in 5% steps in the plugin's settings. It applies right away, no restart needed.

## Install

Needs Sunbird 0.7.1 or newer, on desktop. Older builds refuse to load it.

In Discord go to Settings → Sunbird, choose to install a plugin from a URL and paste:

```
https://raw.githubusercontent.com/verstummter/notification-volume/main/notification-volume.wasm
```

## Building

Needs the nightly in `rust-toolchain.toml`, binaryen's `wasm-opt`, and Sunbird's `plugin-pack`:

```
plugin-pack notification-volume --out .   # writes notification-volume.wasm
```

## License

GPL-3.0-or-later, like Equicord's original. See [LICENSE](LICENSE).
