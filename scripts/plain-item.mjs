import { toPlainSource } from "./plain-source.mjs";

/** `@evilbuttons/<name>-plain`: the button without UI SDK. */
export const PLAIN_SUFFIX = "-plain";

const UI_SDK = /^@ui-sdk\//;

/**
 * The plain registry item for a component built on UI SDK, or null when the
 * component doesn't use it. Shared by the registry build and its test so both
 * produce the same JSON.
 */
export function plainItem(component, content, buildItem) {
  if (!component.dependencies?.some((dep) => UI_SDK.test(dep))) return null;

  return buildItem(
    {
      ...component,
      name: `${component.name}${PLAIN_SUFFIX}`,
      title: `${component.title} (plain)`,
      description: `${component.description} Plain build: a native element, no UI SDK.`,
      dependencies: component.dependencies.filter((dep) => !UI_SDK.test(dep)),
    },
    toPlainSource(content),
  );
}
