import type { Element, ElementContent, Root } from "hast";

const number = /^[+\-−]?[$€£]?\d[\d,]*(\.\d+)?\s?(%|bps|pp|x|[kKMB])?(\s*\[\d+\])?$/;
const placeholder = /^(n\.?m\.?|n\/a|—|–|-)?$/i;

function elements(nodes: ReadonlyArray<ElementContent>, tagNames: ReadonlyArray<string>) {
  return nodes.filter(
    (node): node is Element => node.type === "element" && tagNames.includes(node.tagName),
  );
}

function textOf(node: ElementContent): string {
  if (node.type === "text") return node.value;
  if (node.type === "element") return node.children.map(textOf).join("");
  return "";
}

function alignNumericColumns(table: Element) {
  const rows = elements(table.children, ["thead", "tbody"]).flatMap((section) =>
    elements(section.children, ["tr"]),
  );
  const cellRows = rows.map((row) => elements(row.children, ["th", "td"]));
  const body = cellRows.slice(1);
  const columnCount = cellRows[0]?.length ?? 0;

  for (let column = 0; column < columnCount; column++) {
    const values = body.map((cells) => {
      const cell = cells[column];
      return cell ? textOf(cell).trim() : "";
    });
    const numeric =
      values.some((value) => number.test(value)) &&
      values.every((value) => number.test(value) || placeholder.test(value));
    if (!numeric) continue;
    for (const cells of cellRows) {
      const cell = cells[column];
      if (cell && cell.properties["align"] === undefined) cell.properties["align"] = "right";
    }
  }
}

function visit(node: Root | Element) {
  for (const child of node.children) {
    if (child.type !== "element") continue;
    if (child.tagName === "table") alignNumericColumns(child);
    else visit(child);
  }
}

export function rehypeNumericColumns() {
  return visit;
}
