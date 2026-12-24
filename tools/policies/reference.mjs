// The reference of the policies: a page for the documentation and, for the tests, how to apply each one of them.
import { slug } from "../markdown.mjs";
import { categories, policies } from "./policies.mjs";
import { KEY, SUGGESTED, idOf, isNumber, start, words as templates } from "./templates.mjs";

const ENGLISH = 2;
const words = {
  count: [
    "São {n} políticas. As {d} marcadas com ✓ também existem como valor padrão.",
    "Son {n} directivas. Las {d} marcadas con ✓ también existen como valor predeterminado.",
    "There are {n} policies. The {d} marked with ✓ also exist as a default value.",
  ],
  inIntune: ["No Intune:", "En Intune:", ""],
  alsoDefault: [
    "Também existe como valor padrão, que a pessoa pode mudar.",
    "También existe como valor predeterminado, que la persona puede cambiar.",
    "It also exists as a default value, which people can change.",
  ],
  since: ["Desde a versão {v}.", "Desde la versión {v}.", "Since version {v}."],
  general: ["Regra geral", "Regla general", "General rule"],
  policy: ["Política", "Directiva", "Policy"],
  value: ["Valor no registro", "Valor en el registro", "Registry value"],
  alsoColumn: ["Também como padrão", "También como predeterminado", "Also as a default"],
  state: ["Estado", "Estado", "State"],
  effect: ["O que acontece", "Qué ocurre", "What happens"],
  choice: ["Opção", "Opción", "Choice"],
  field: ["Campo", "Campo", "Field"],
  accepts: ["Aceita", "Acepta", "Accepts"],
  begins: ["Vem com", "Viene con", "Starts with"],
  nothing: ["em branco", "en blanco", "empty"],
  text: ["texto de até {n} caracteres", "texto de hasta {n} caracteres", "text of up to {n} characters"],
  number: ["número de {a} a {b}", "número de {a} a {b}", "number from {a} to {b}"],
  check: ["`1` (ligado) ou `0` (desligado)", "`1` (activado) o `0` (desactivado)", "`1` (on) or `0` (off)"],
  technical: ["Registro e OMA-URI", "Registro y OMA-URI", "Registry and OMA-URI"],
  command: ["Registro, para testar em um computador:", "Registro, para probar en un equipo:", "Registry, to test on one computer:"],
  uri: ["OMA-URI, política obrigatória:", "OMA-URI, directiva obligatoria:", "OMA-URI, mandatory policy:"],
  defaultUri: [
    "OMA-URI, valor padrão que a pessoa pode mudar:",
    "OMA-URI, valor predeterminado que la persona puede cambiar:",
    "OMA-URI, default value that people can change:",
  ],
  data: ["Valor (cadeia de caracteres):", "Valor (cadena):", "Value (string):"],
};

const valuesOf = (p) => (p.fields ?? [{ value: p.name }]).map((f) => f.value);
/// What the reference writes in a field.
const example = (f, l) => (Array.isArray(f.example) ? f.example[l] : (f.example ?? start(f, l) ?? ""));

/// Where the Intune management extension of Windows finds a policy, once the template is there as AtlasScreenShot.
function uri(p, suffix) {
  const root = `Cat_AtlasScreenShot${suffix ? `~Cat_AtlasScreenShot${suffix}` : ""}`;
  const area = `AtlasScreenShot~Policy~${root}${p.category ? `~Cat_${p.category}${suffix}` : ""}`;
  return `./Device/Vendor/MSFT/Policy/Config/${area}/${idOf(p, suffix)}`;
}

const quoted = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");
function data(p, l) {
  const one = (f) => `<data id="El_${f.value}" value="${f.kind === "boolean" ? "true" : quoted(String(example(f, l)))}"/>`;
  return ["<enabled/>", ...(p.fields ?? []).map(one)];
}

/// What ends in the registry.
function registry(p, l, suffix) {
  const key = `${KEY}${suffix ? "\\Recommended" : ""}`;
  if (!p.fields) return [{ key, name: p.name, type: "REG_DWORD", data: 1 }];
  return p.fields.map((f) => {
    const v = f.kind === "boolean" ? 1 : example(f, l);
    return { key, name: f.value, type: isNumber(v) ? "REG_DWORD" : "REG_SZ", data: v };
  });
}

/// Every policy with an example, for the tests: the address, what to send there and what has to be in the registry.
export const examples = () =>
  policies.flatMap((p) =>
    ["", ...(p.suggest ? [SUGGESTED] : [])].map((suffix) => ({
      name: idOf(p, suffix),
      uri: uri(p, suffix),
      data: data(p, ENGLISH).join(""),
      registry: registry(p, ENGLISH, suffix),
    })),
  );

// ---- Page ----------------------------------------------------------------------------------------------------------

const cell = (s) => String(s).replaceAll("|", "\\|");
const table = (head, rows) => [head, head.map((h) => (h === "" ? "" : "---")), ...rows].map((r) => `| ${r.map(cell).join(" | ")} |`);
const block = (language, lines) => ["```" + language, ...lines, "```", ""];

function fields(p, l) {
  const label = (f) => f.label[l].replace(/:$/, "");
  const accepts = (f) => {
    if (f.kind === "text") return words.text[l].replace("{n}", f.max);
    if (f.kind === "boolean") return words.check[l];
    return words.number[l].replace("{a}", f.min).replace("{b}", f.max);
  };
  const first = (f) => (f.kind === "boolean" ? "`0`" : start(f, l) === undefined ? words.nothing[l] : `\`${start(f, l)}\``);
  const lists = p.fields.filter((f) => f.kind === "enum");
  const others = p.fields.filter((f) => f.kind !== "enum");
  const lines = lists.flatMap((f) => {
    const head = [`${words.choice[l]} (\`${f.value}\`)`, words.value[l]];
    return [...table(head, f.items.map(([v, , name]) => [name[l], `\`${v}\``])), ""];
  });
  if (others.length) {
    const head = [words.field[l], words.value[l], words.accepts[l], words.begins[l]];
    lines.push(...table(head, others.map((f) => [label(f), `\`${f.value}\``, accepts(f), first(f)])), "");
  }
  return lines;
}

function technical(p, l) {
  const written = (v) => (isNumber(v) ? v : `"${v}"`);
  const command = (r) => `reg add "HKLM\\${r.key}" /v ${r.name} /t ${r.type} /d ${written(r.data)} /f`;
  return [
    "<details>",
    `<summary>${words.technical[l]}</summary>`,
    "",
    words.command[l],
    "",
    ...block("powershell", registry(p, l, "").map(command)),
    words.uri[l],
    "",
    ...block("text", [uri(p, "")]),
    ...(p.suggest ? [words.defaultUri[l], "", ...block("text", [uri(p, SUGGESTED)])] : []),
    words.data[l],
    "",
    ...block("xml", data(p, l)),
    "</details>",
    "",
  ];
}

function policy(p, l) {
  const facts = [
    ...(l === ENGLISH ? [] : [`${words.inIntune[l]} **${p.title[ENGLISH]}**.`]),
    ...(p.since ? [words.since[l].replace("{v}", p.since)] : []),
    ...(p.suggest ? [words.alsoDefault[l]] : []),
  ];
  const states = [
    [templates.enabled[l], p.on?.[l]],
    [templates.disabled[l], p.off?.[l]],
    [templates.unset[l], p.unset[l]],
  ];
  return [
    `#### ${p.title[l]}`,
    "",
    ...(facts.length ? [facts.join(" "), ""] : []),
    p.about[l],
    "",
    ...(p.more ? [p.more[l], ""] : []),
    ...(p.fields ? [...fields(p, l), `**${templates.unset[l]}:** ${p.unset[l]}`] : table([words.state[l], words.effect[l]], states)),
    "",
    ...technical(p, l),
  ];
}

/// The part of the page that comes from here, in a language.
export function reference(l) {
  const sections = [
    { title: words.general[l], about: [], all: policies.filter((p) => !p.category) },
    ...Object.entries(categories).map(([c, { title, about }]) => ({
      title: title[l],
      about: [about[l], ""],
      all: policies.filter((p) => p.category === c),
    })),
  ];
  const titles = sections.flatMap((s) => [s.title, ...s.all.map((p) => p.title[l])]).map(slug);
  const twice = titles.find((t, i) => titles.indexOf(t) !== i);
  if (twice) throw new Error(`two headings of the reference are ${twice}`);

  const link = (title) => `[${title}](#${slug(title)})`;
  const registryOf = (p) => {
    const all = valuesOf(p).map((v) => `\`${v}\``);
    return all.length > 3 ? `${all[0]} + ${all.length - 1}` : all.join(", ");
  };
  const row = (p) => [link(p.title[l]), registryOf(p), p.suggest ? "✓" : ""];
  const count = words.count[l].replace("{n}", policies.length).replace("{d}", policies.filter((p) => p.suggest).length);
  return [
    count,
    "",
    ...sections.map((s) => `- ${link(s.title)}`),
    "",
    ...sections.flatMap((s) => [
      `### ${s.title}`,
      "",
      ...s.about,
      ...(s.all.length > 1 ? [...table([words.policy[l], words.value[l], words.alsoColumn[l]], s.all.map(row)), ""] : []),
      ...s.all.flatMap((p) => policy(p, l)),
    ]),
  ].join("\n");
}
