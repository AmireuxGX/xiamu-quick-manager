interface Props {
  name: string;
  icon?: string | null;
  size?: number;
  radius?: number;
}

function hashHue(text: string): number {
  let h = 0;
  for (let i = 0; i < text.length; i += 1) h = (h * 31 + text.charCodeAt(i)) % 360;
  return h;
}

export function AppIcon({ name, icon, size = 40, radius }: Props) {
  const r = radius ?? Math.round(size * 0.28);
  if (icon) {
    return (
      <img
        className="app-icon"
        src={icon}
        width={size}
        height={size}
        style={{ width: size, height: size, borderRadius: r }}
        alt=""
        draggable={false}
      />
    );
  }
  const hue = hashHue(name || "?");
  const ch = (name || "?").trim().charAt(0);
  return (
    <div
      className="app-icon app-icon-fallback"
      style={{
        width: size,
        height: size,
        borderRadius: r,
        fontSize: size * 0.44,
        background: `linear-gradient(160deg, hsl(${hue} 82% 66%), hsl(${(hue + 34) % 360} 76% 54%))`,
      }}
    >
      {ch}
    </div>
  );
}
