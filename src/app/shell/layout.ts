/**
 * The sizes of the workspace (docs: plan/steps/app/step_2.md, П 1). Numbers are pixels, strings with `%` -
 * a share of the workspace; the layout is kept between launches under `WORKSPACE_LAYOUT_ID`.
 */
export const WORKSPACE_LAYOUT_ID = "workspace";

export const CARD_PANEL = {
  id: "card",
  defaultSize: 360,
  minSize: 280,
  maxSize: "50%",
} as const;

export const TREE_PANEL_ID = "tree";
