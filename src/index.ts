// setSoundVolume is newer than some Sunbird builds, so it may be missing.
const ui = phoenix.ui as Phoenix.Ui & { setSoundVolume?: (volume: number) => Phoenix.Remover };
let restore: Phoenix.Remover | undefined;

function apply(percent: string) {
  restore?.();
  restore = undefined;
  const volume = Number(percent);
  if (!Number.isFinite(volume) || volume >= 100) return;
  if (!ui.setSoundVolume) {
    phoenix.log.warn("notification-volume: this Sunbird has no setSoundVolume yet, update Sunbird");
    return;
  }
  restore = ui.setSoundVolume(Math.max(0, volume) / 100);
}

const settings = phoenix.settings.define({
  level: {
    type: "select",
    title: "Notification volume",
    description: "Volume of notifications and in-app sounds (Windows desktop for now)",
    options: [
      { value: "0", label: "0% (muted)" },
      { value: "25", label: "25%" },
      { value: "50", label: "50%" },
      { value: "75", label: "75%" },
      { value: "100", label: "100% (unchanged)" },
    ],
    default: "100",
    onChange: apply,
  },
});

apply(settings.level);
