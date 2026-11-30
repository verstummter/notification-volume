# notification-volume

A [Sunbird](https://github.com/sunbird-tools/sunbird) plugin that lets you turn Discord's own sounds down (message notifications, joins, mutes and the other in-app sounds) without touching voice, video or your system volume. Ported from Equicord's NotificationVolume.

Pick 0%, 25%, 50%, 75% or 100% in the plugin's settings.

## Install

Needs a Sunbird with `phoenix.ui.setSoundVolume`, which isn't in a release yet. On older builds the plugin loads but leaves the volume alone and says so in the log. The volume only changes on Windows desktop for now.

In Discord go to Settings → Sunbird, choose to install a plugin from a URL and paste:

```
https://raw.githubusercontent.com/verstummter/notification-volume/main/notification-volume.js
```

## Building

```
npm install
npm run types   # fetches Sunbird's phoenix.d.ts
npm run check
npm run build   # writes notification-volume.js
```

## License

GPL-3.0-or-later, like Equicord's original.
