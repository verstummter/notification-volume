// @description Save your ears and set a separate volume for notifications and in-app sounds
// @version 0.1.0
// @author verstummter
"use strict";
(() => {
  // src/index.ts
  var ui = phoenix.ui;
  var restore;
  function apply(percent) {
    restore?.();
    restore = void 0;
    const volume = Number(percent);
    if (!Number.isFinite(volume) || volume >= 100) return;
    if (!ui.setSoundVolume) {
      phoenix.log.warn("notification-volume: this Sunbird has no setSoundVolume yet, update Sunbird");
      return;
    }
    restore = ui.setSoundVolume(Math.max(0, volume) / 100);
  }
  var settings = phoenix.settings.define({
    level: {
      type: "select",
      title: "Notification volume",
      description: "Volume of notifications and in-app sounds (Windows desktop for now)",
      options: [
        { value: "0", label: "0% (muted)" },
        { value: "25", label: "25%" },
        { value: "50", label: "50%" },
        { value: "75", label: "75%" },
        { value: "100", label: "100% (unchanged)" }
      ],
      default: "100",
      onChange: apply
    }
  });
  apply(settings.level);
})();
