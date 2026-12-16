/**
 * Turns a button built on UI SDK's Button primitive into the same button on a
 * native element, for the `<name>-plain` registry items. UI SDK only adds the
 * primitive's behaviour layer, so the plain build swaps:
 *
 *   <Button {...props}>…</Button>                       → <button {...props}>…</button>
 *   <Button {...props} render={<motion.button {...m} />}> → <motion.button {...m} {...props}>
 *
 * and drops the `@ui-sdk/react/button` import. Throws on anything it doesn't
 * recognise so a new pattern fails the registry build instead of shipping a
 * broken file.
 */

const IMPORT = /^import \{ Button \} from "@ui-sdk\/react\/button";?\r?\n/m;

/** Index just past the string starting at `i` (quote char at `i`). */
function skipString(src, i) {
  const quote = src[i];
  for (let j = i + 1; j < src.length; j++) {
    if (src[j] === "\\") {
      j++;
      continue;
    }
    if (quote === "`" && src[j] === "$" && src[j + 1] === "{") {
      j = skipBraces(src, j + 1) - 1;
      continue;
    }
    if (src[j] === quote) return j + 1;
  }
  throw new Error("plain-source: unterminated string");
}

/** Index just past the `{…}` block starting at `i` (`{` at `i`). */
function skipBraces(src, i) {
  let depth = 0;
  for (let j = i; j < src.length; j++) {
    const c = src[j];
    if (c === '"' || c === "'" || c === "`") {
      j = skipString(src, j) - 1;
    } else if (c === "/" && src[j + 1] === "/") {
      j = src.indexOf("\n", j);
    } else if (c === "/" && src[j + 1] === "*") {
      j = src.indexOf("*/", j) + 1;
    } else if (c === "{") {
      depth++;
    } else if (c === "}") {
      depth--;
      if (depth === 0) return j + 1;
    }
  }
  throw new Error("plain-source: unbalanced braces");
}

/**
 * Splits the JSX opening tag starting at `start` (`<` at `start`) into its
 * attribute text and where it ends. Attribute values in quotes or braces are
 * skipped whole, so `>` inside them doesn't end the tag.
 */
function readOpeningTag(src, start, name) {
  let i = start + 1 + name.length;
  const attrsStart = i;
  while (i < src.length) {
    const c = src[i];
    if (c === "{") i = skipBraces(src, i);
    else if (c === '"' || c === "'") i = skipString(src, i);
    else if (c === "/" && src[i + 1] === ">") {
      return { attrs: src.slice(attrsStart, i), end: i + 2, selfClosing: true };
    } else if (c === ">") {
      return { attrs: src.slice(attrsStart, i), end: i + 1, selfClosing: false };
    } else i++;
  }
  throw new Error(`plain-source: unterminated <${name}>`);
}

/**
 * Splits attribute text into whole attributes (`a`, `a="…"`, `a={…}`,
 * `{...spread}`), each with its absolute offset in `src`.
 */
function tokenizeAttrs(src, from, to) {
  const tokens = [];
  let i = from;
  while (i < to) {
    if (/\s/.test(src[i])) {
      i++;
      continue;
    }
    const start = i;
    if (src[i] === "{") {
      i = skipBraces(src, i);
    } else {
      while (i < to && /[\w:.-]/.test(src[i])) i++;
      if (src[i] === "=") {
        i++;
        i = src[i] === "{" ? skipBraces(src, i) : skipString(src, i);
      }
    }
    if (i === start) throw new Error(`plain-source: can't read attribute at ${src.slice(i, i + 40)}`);
    tokens.push({ start, text: src.slice(start, i) });
  }
  return tokens;
}

function column(src, at) {
  return at - (src.lastIndexOf("\n", at - 1) + 1);
}

/** Re-indents an attribute's continuation lines when it moves to `col`. */
function moveTo(src, token, col) {
  const delta = col - column(src, token.start);
  if (delta === 0) return token.text;
  return token.text
    .split("\n")
    .map((line, n) => {
      if (n === 0) return line;
      if (delta > 0) return " ".repeat(delta) + line;
      const strip = Math.min(-delta, line.match(/^ */)[0].length);
      return line.slice(strip);
    })
    .join("\n");
}

export function toPlainSource(source) {
  if (!IMPORT.test(source)) {
    throw new Error("plain-source: no UI SDK Button import");
  }

  let src = source.replace(IMPORT, "");
  let out = "";
  let cursor = 0;

  for (;;) {
    const start = src.indexOf("<Button", cursor);
    if (start === -1) break;
    // `<ButtonGroup`, `<ButtonPrimitive`… aren't ours.
    if (/[\w.]/.test(src[start + 7])) {
      out += src.slice(cursor, start + 7);
      cursor = start + 7;
      continue;
    }

    const tag = readOpeningTag(src, start, "Button");
    const attrsFrom = start + "<Button".length;
    const attrsTo = attrsFrom + tag.attrs.length;
    const tokens = tokenizeAttrs(src, attrsFrom, attrsTo);
    const render = tokens.find((t) => t.text.startsWith("render="));
    let element = "button";

    out += src.slice(cursor, start);
    if (!render) {
      out += `<button${tag.attrs}${tag.selfClosing ? "/>" : ">"}`;
    } else {
      // render={<motion.button … />}: that element becomes the root, carrying
      // its own props first and then Button's, so a caller's {...props} spread still wins.
      const open = render.start + "render=".length;
      const inner = src.slice(open + 1, open + render.text.length - "render=".length - 1);
      const lead = inner.length - inner.trimStart().length;
      const elStart = open + 1 + lead;
      const match = src.slice(elStart).match(/^<([A-Za-z][\w.]*)/);
      const elEnd = src.lastIndexOf("/>", open + render.text.length - "render=".length);
      if (!match || elEnd < elStart) {
        throw new Error(`plain-source: unsupported render prop: ${inner.trim().slice(0, 80)}`);
      }
      element = match[1];
      const own = tokenizeAttrs(src, elStart + match[0].length, elEnd);
      const indent = column(src, start);
      const pad = " ".repeat(indent + 2);
      const attrs = [...own, ...tokens.filter((t) => t !== render)]
        .map((t) => pad + moveTo(src, t, indent + 2))
        .join("\n");
      out += `<${element}\n${attrs}\n${" ".repeat(indent)}${tag.selfClosing ? "/>" : ">"}`;
    }
    cursor = tag.end;

    if (!tag.selfClosing) {
      const close = src.indexOf("</Button>", cursor);
      if (close === -1) throw new Error("plain-source: missing </Button>");
      // Buttons never nest, so the next closing tag is this one's.
      const nested = src.indexOf("<Button", cursor);
      if (nested !== -1 && nested < close) {
        throw new Error("plain-source: nested <Button> isn't supported");
      }
      src = `${src.slice(0, close)}</${element}>${src.slice(close + "</Button>".length)}`;
    }
  }

  out += src.slice(cursor);

  // A stray reference (a type, a variable) would break the plain build.
  const stray = out
    .split("\n")
    .find((line) => /<\/?Button\b|\bButton\./.test(line));
  if (stray) throw new Error(`plain-source: leftover Button: ${stray.trim()}`);

  return out;
}
