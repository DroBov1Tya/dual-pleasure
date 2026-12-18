import type { ControllerKind } from "../api/types";
import { h } from "./dom";

const photos: Record<ControllerKind, string> = {
  dual_sense: "dualsense",
  dual_sense_edge: "edge",
  dual_shock4: "ds4",
  xbox: "xbox",
  generic: "xbox",
};

export function controllerImage(kind: ControllerKind, width: number, alt = "") {
  return h("img", { src: `/controllers/${photos[kind]}.png`, width, alt, draggable: "false" });
}
