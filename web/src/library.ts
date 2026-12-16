import after from "../../fixtures/after.png";
import botanical from "../../fixtures/botanical.png";
import forma from "../../fixtures/forma.png";
import geometry from "../../fixtures/geometry.png";
import ochre from "../../fixtures/ochre.png";
import sienna from "../../fixtures/sienna.png";

export type Story = {
  id: string;
  title: string;
  kind: string;
  image: string;
  palette: string[];
  summary: string;
  prompt: string;
};

export const GALLERY: Story[] = [
  {
    id: "geometry",
    title: "Soft Geometry",
    kind: "Object",
    image: geometry,
    palette: ["#7E9BB5", "#D7E4EA", "#EEF3F1", "#A9C0CE"],
    summary: "A quiet object study. Cool blue, a pale sphere, and a lot of empty ground.",
    prompt:
      "Design a quiet object study. Use one cool color, soft shadows, and generous empty ground around two simple forms.",
  },
  {
    id: "sienna",
    title: "Sienna Archive",
    kind: "Archive",
    image: sienna,
    palette: ["#C48978", "#8E4E45", "#E8C4B4", "#A56A58"],
    summary: "An archive of clay arches. Warm ground, large shapes, small type.",
    prompt:
      "Design an archive page around warm clay arches. Keep the shapes large and the type small.",
  },
  {
    id: "after",
    title: "After Hours",
    kind: "Dashboard",
    image: after,
    palette: ["#101612", "#1C3A2A", "#B6E38A", "#E7F6D8"],
    summary: "A dark metrics view. Charcoal surface, green only where it matters.",
    prompt:
      "Design a dark metrics screen for a different domain. Keep labels compact, reserve green for emphasis, and give every trend a text equivalent.",
  },
  {
    id: "forma",
    title: "Forma Objects",
    kind: "Product",
    image: forma,
    palette: ["#E6E4DB", "#C8AD92", "#B2A593", "#F7F4EE"],
    summary: "A quiet product page. One sculptural object, short type, one action.",
    prompt:
      "Build a minimal product page around a new object. Use a single dominant visual, a short feature statement, and a clear primary action.",
  },
  {
    id: "ochre",
    title: "Still Life in Ochre",
    kind: "Still life",
    image: ochre,
    palette: ["#C8884A", "#E6D3B0", "#8C6239", "#F4E7D2"],
    summary: "Two rounded forms on a warm ochre ground. Nothing extra.",
    prompt:
      "Design a still life layout. Two rounded forms, a warm ground, and no extra decoration.",
  },
  {
    id: "botanical",
    title: "Botanical Fieldnotes",
    kind: "Editorial",
    image: botanical,
    palette: ["#E7E4D4", "#3E4A32", "#8A9A6A", "#F4F1E6"],
    summary: "An editorial field guide. Generous margins, warm paper, olive accents.",
    prompt:
      "Design an editorial guide for a new subject. Use a large serif title, a compact metadata line, and ample breathing room. Keep the text contrast strong.",
  },
];

export const STORIES = ["botanical", "forma", "after"].map(
  (id) => GALLERY.find((story) => story.id === id)!,
);

export const STEPS = [
  {
    id: "capture",
    title: "Capture",
    text: "Drop a screenshot, or point at a page. The reference stays on your Mac.",
  },
  {
    id: "guide",
    title: "Write",
    text: "The colors are measured. You write the guidance an agent should follow.",
  },
  {
    id: "handoff",
    title: "Hand off",
    text: "Download DESIGN.md. The agent reads a specification, not a guess.",
  },
] as const;

export type StepId = (typeof STEPS)[number]["id"];
