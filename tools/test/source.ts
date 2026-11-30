// Code read out of the original project's components, to be run here with
// stand-ins for what it reaches (right-click.test.ts, paste.test.ts). Such
// code lives inside a component's effect, where nothing can import it, and
// moving it out would add lines the fork changes in their files.
import { transformWithEsbuild } from "vite";

/** The text of `const name = …;` in `source` (an arrow function, to its
 *  closing `};` at the same indent, or one line ending in `;`). */
export const declaration = (source: string, name: string, file = "the file"): string => {
  const start = new RegExp(`^( *)const ${name} = `, "m").exec(source);
  if (!start) throw new Error(`${file} has no ${name}`);
  const indent = start[1];
  const from = start.index;
  const line = source.indexOf("\n", from);
  // One line, or a block that closes at its own indent.
  if (source.slice(from, line).trimEnd().endsWith(";")) return source.slice(from, line);
  const end = source.indexOf(`\n${indent}};`, from);
  if (end < 0) throw new Error(`${file}'s ${name} doesn't close at its own indent`);
  return source.slice(from, end + indent.length + 3);
};

/** The function of an object's property `name: (…) => {…},` in `source`, to
 *  its closing `},` at the same indent, as `const name = (…) => {…};`. */
export const property = (source: string, name: string, file = "the file"): string => {
  const start = new RegExp(`^( *)${name}: \\(`, "m").exec(source);
  if (!start) throw new Error(`${file} has no ${name}`);
  const indent = start[1];
  const end = source.indexOf(`\n${indent}},`, start.index);
  if (end < 0) throw new Error(`${file}'s ${name} doesn't close at its own indent`);
  return `const ${name} = ${source.slice(start.index + indent.length + name.length + 2, end + indent.length + 2)};`;
};

/** `names`, declared in `source` in this order, as one function body that
 *  returns `result` (an expression over them), with the types taken off. */
export const runnable = (source: string, names: string[], result: string, file?: string): Promise<string> =>
  compiled(names.map((n) => declaration(source, n, file)).join("\n"), result);

/** `code` (TypeScript, from declaration or property) as one function body
 *  that returns `result`, with the types taken off. */
export const compiled = async (code: string, result: string): Promise<string> => {
  const out = await transformWithEsbuild(code, "extracted.ts", { loader: "ts" });
  return `${out.code}\nreturn ${result};`;
};

/** Run `body` (from runnable) with `env`'s values under their names. */
export const run = <T>(body: string, env: Record<string, unknown>): T =>
  (new Function(...Object.keys(env), body) as (...a: unknown[]) => T)(...Object.values(env));
