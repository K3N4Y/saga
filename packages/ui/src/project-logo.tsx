import { useMemo } from "react";

type Point = readonly [number, number];
type Rng = () => number;

const shapeColors = [
  "#e8775a",
  "#f2b544",
  "#8cc084",
  "#6fa8dc",
  "#a98be0",
  "#f29cb7",
  "#4db6ac",
  "#f4a259",
] as const;

function seededRng(name: string): Rng {
  let hash = 2166136261;
  for (let i = 0; i < name.length; i++) {
    hash = Math.imul(hash ^ name.charCodeAt(i), 16777619);
  }
  let state = hash >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const between = (rng: Rng, min: number, max: number) => min + rng() * (max - min);
const fmt = ([x, y]: Point) => `${x.toFixed(1)},${y.toFixed(1)}`;

function closedCurve(points: readonly Point[]): string {
  const n = points.length;
  const at = (i: number) => points[(i + n) % n]!;
  let d = `M${fmt(at(0))}`;
  for (let i = 0; i < n; i++) {
    const [p0, p1, p2, p3] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    const c1: Point = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
    const c2: Point = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
    d += `C${fmt(c1)} ${fmt(c2)} ${fmt(p2)}`;
  }
  return `${d}Z`;
}

function polyline(points: readonly Point[]): string {
  return `M${points.map(fmt).join("L")}`;
}

function radial(
  count: number,
  radiusAt: (i: number, angle: number) => number,
  cx: number,
  cy: number,
) {
  return Array.from({ length: count }, (_, i): Point => {
    const angle = (i / count) * Math.PI * 2;
    const r = radiusAt(i, angle);
    return [cx + Math.cos(angle) * r, cy + Math.sin(angle) * r];
  });
}

const shapes: ReadonlyArray<(rng: Rng, cx: number, cy: number, r: number) => string> = [
  (rng, cx, cy, r) => closedCurve(radial(7, () => r * between(rng, 0.86, 1.1), cx, cy)),
  (_, cx, cy, r) => closedCurve(radial(12, () => r, cx, cy)),
  (rng, cx, cy, r) => {
    const petals = Math.floor(between(rng, 5, 8));
    return closedCurve(radial(petals * 2, (i) => (i % 2 ? r * 0.88 : r * 1.04), cx, cy));
  },
  (_, cx, cy, r) =>
    closedCurve(
      radial(16, (_i, a) => (r * 0.98) / (Math.cos(a) ** 4 + Math.sin(a) ** 4) ** 0.25, cx, cy),
    ),
  (rng, cx, cy, r) => {
    const tilt = between(rng, -0.6, 0.6);
    return closedCurve(
      Array.from({ length: 12 }, (_, i): Point => {
        const a = (i / 12) * Math.PI * 2;
        const [x, y] = [Math.cos(a) * r * 1.12, Math.sin(a) * r * 0.8];
        return [
          cx + x * Math.cos(tilt) - y * Math.sin(tilt),
          cy + x * Math.sin(tilt) + y * Math.cos(tilt),
        ];
      }),
    );
  },
  (_, cx, cy, r) => {
    const [left, right, top, bottom] = [cx - r * 0.9, cx + r * 0.9, cy - r * 0.05, cy + r];
    return `M${fmt([left, bottom])}V${top.toFixed(1)}A${(r * 0.9).toFixed(1)} ${(r * 0.9).toFixed(1)} 0 0 1 ${fmt([right, top])}V${bottom.toFixed(1)}Z`;
  },
];

function fitWidth(points: readonly Point[], width: number): Point[] {
  const xs = points.map(([x]) => x);
  const ys = points.map(([, y]) => y);
  const [minX, maxX, minY, maxY] = [
    Math.min(...xs),
    Math.max(...xs),
    Math.min(...ys),
    Math.max(...ys),
  ];
  const scale = width / (maxX - minX);
  const [midX, midY] = [(minX + maxX) / 2, (minY + maxY) / 2];
  return points.map(([x, y]): Point => [(x - midX) * scale, (y - midY) * scale]);
}

const samples = (count: number, at: (t: number) => Point) =>
  Array.from({ length: count + 1 }, (_, i) => at(i / count));

const lines: ReadonlyArray<(rng: Rng) => string> = [
  (rng) => {
    const loops = Math.floor(between(rng, 2, 4));
    const reach = between(rng, 2.4, 3);
    const span = Math.PI * 2 * loops + Math.PI;
    return polyline(
      fitWidth(
        samples(loops * 40, (t) => {
          const a = t * span;
          return [a - reach * Math.sin(a), reach * Math.cos(a)];
        }),
        between(rng, 58, 70),
      ),
    );
  },
  (rng) => {
    const cycles = between(rng, 1.5, 3);
    const amplitude = between(rng, 0.12, 0.22);
    return polyline(
      fitWidth(
        samples(80, (t) => [t, Math.sin(t * cycles * Math.PI * 2) * amplitude]),
        between(rng, 56, 68),
      ),
    );
  },
  (rng) => {
    const peaks = Math.floor(between(rng, 3, 6));
    const height = between(rng, 0.12, 0.2);
    return polyline(
      fitWidth(
        Array.from({ length: peaks * 2 + 1 }, (_, i): Point => [
          i,
          i % 2 ? -height * peaks * 2 : 0,
        ]),
        between(rng, 48, 60),
      ),
    );
  },
  (rng) => {
    const turns = between(rng, 2, 3);
    return polyline(
      fitWidth(
        samples(Math.ceil(turns * 40), (t) => {
          const a = t * turns * Math.PI * 2;
          return [Math.cos(a) * t, Math.sin(a) * t];
        }),
        between(rng, 30, 38),
      ),
    );
  },
];

function logoFor(name: string) {
  const rng = seededRng(name);
  const cx = 50 + between(rng, -2, 2);
  const cy = 50 + between(rng, -2, 2);
  return {
    shape: shapes[Math.floor(rng() * shapes.length)]!(rng, cx, cy, between(rng, 40, 43)),
    color: shapeColors[Math.floor(rng() * shapeColors.length)]!,
    line: lines[Math.floor(rng() * lines.length)]!(rng),
    lineTransform: `translate(${(50 + between(rng, -4, 4)).toFixed(1)} ${(50 + between(rng, -6, 6)).toFixed(1)}) rotate(${between(rng, -20, 20).toFixed(1)})`,
  };
}

export function ProjectLogo({ name, size = 20 }: { name: string; size?: number }) {
  const logo = useMemo(() => logoFor(name), [name]);

  return (
    <svg viewBox="0 0 100 100" width={size} height={size} aria-hidden className="shrink-0">
      <path d={logo.shape} fill={logo.color} />
      <path
        d={logo.line}
        transform={logo.lineTransform}
        fill="none"
        stroke="#1f1f1f"
        strokeWidth="7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
