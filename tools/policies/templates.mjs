// The policy templates: one ADMX and an ADML for each language, from what is in policies.mjs.
import { categories, policies } from "./policies.mjs";

/// It grows when a policy, a field or a text changes. Windows wants the same one in every file.
const REVISION = "2.1";
export const KEY = "Software\\Policies\\AtlasScreenShot";
/// The same names, as values that the person can change: another branch of the tree and another key.
export const SUGGESTED = "_Recommended";

/// Texts that are not of one policy. In Portuguese, Spanish and English.
export const words = {
  product: ["Atlas ScreenShot", "Atlas ScreenShot", "Atlas ScreenShot"],
  productAbout: [
    "Captura de tela com anotações. As políticas valem na hora, sem reiniciar o Atlas, e o computador vale mais do que o usuário.",
    "Captura de pantalla con anotaciones. Las directivas se aplican al instante, sin reiniciar Atlas, y el equipo vale más que el usuario.",
    "Screen capture with markup. The policies apply right away, without restarting Atlas, and the computer is worth more than the user.",
  ],
  file: [
    "Modelos administrativos do Atlas ScreenShot para Política de Grupo e Microsoft Intune.",
    "Plantillas administrativas de Atlas ScreenShot para directiva de grupo y Microsoft Intune.",
    "Administrative templates of Atlas ScreenShot for Group Policy and Microsoft Intune.",
  ],
  suggested: [
    "Valores padrão (a pessoa pode mudar)",
    "Valores predeterminados (la persona puede cambiarlos)",
    "Default values (people can change them)",
  ],
  suggestedAbout: [
    "As mesmas opções, como sugestão: valem para quem nunca mexeu nelas, e a escolha da pessoa vale mais. Se a mesma opção também estiver definida como obrigatória, a obrigatória vale.",
    "Las mismas opciones, como sugerencia: se aplican a quien nunca las cambió, y la elección de la persona vale más. Si la misma opción también está definida como obligatoria, se aplica la obligatoria.",
    "The same options, as a suggestion: they apply to whoever never changed them, and what a person chooses is worth more. When the same option is also defined as mandatory, the mandatory one is used.",
  ],
  suggestedTitle: ["(a pessoa pode mudar)", "(la persona puede cambiarlo)", "(people can change it)"],
  suggestedNote: [
    "Valor de quem nunca mexeu nesta opção. A pessoa pode mudar, e a escolha dela fica.",
    "Valor de quien nunca cambió esta opción. La persona puede cambiarlo, y su elección queda.",
    "Value of whoever never changed this option. People can change it, and what they choose stays.",
  ],
  suggestedOn: ["A opção vem ligada.", "La opción viene activada.", "The option comes turned on."],
  suggestedOff: ["A opção vem desligada.", "La opción viene desactivada.", "The option comes turned off."],
  enabled: ["Habilitado", "Habilitada", "Enabled"],
  disabled: ["Desabilitado", "Deshabilitada", "Disabled"],
  unset: ["Não configurado", "No configurada", "Not configured"],
  byFields: ["Vale o que estiver nos campos.", "Se aplica lo que esté en los campos.", "What is in the fields is used."],
  likeUnset: ["O mesmo que Não configurado.", "Lo mismo que No configurada.", "The same as Not configured."],
  registry: ["Registro", "Registro", "Registry"],
  or: ["ou", "o", "or"],
  text: ["texto", "texto", "text"],
  versions: {
    Atlas_1_2: ["Atlas ScreenShot 1.2 ou mais recente", "Atlas ScreenShot 1.2 o posterior", "Atlas ScreenShot 1.2 or later"],
    Atlas_2_0_2: ["Atlas ScreenShot 2.0.2 ou mais recente", "Atlas ScreenShot 2.0.2 o posterior", "Atlas ScreenShot 2.0.2 or later"],
  },

};

const escape = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
export const twins = policies.filter((p) => p.suggest);
export const isNumber = (v) => typeof v === "number";
/// What a field starts with, in a language.
export const start = (f, l) => (Array.isArray(f.start) ? f.start[l] : f.start);

// ---- ADMX ----------------------------------------------------------------------------------------------------------

function admxElement(f) {
  const id = `id="El_${f.value}" valueName="${f.value}"`;
  if (f.kind === "text") return [`<text ${id} maxLength="${f.max}" />`];
  if (f.kind === "decimal") return [`<decimal ${id} minValue="${f.min}" maxValue="${f.max}" />`];
  if (f.kind === "boolean") {
    return [
      `<boolean ${id}>`,
      `  <trueValue><decimal value="1" /></trueValue>`,
      `  <falseValue><decimal value="0" /></falseValue>`,
      `</boolean>`,
    ];
  }
  const written = (v) => (isNumber(v) ? `<decimal value="${v}" />` : `<string>${escape(v)}</string>`);
  const items = f.items.map(([v, name]) => `  <item displayName="$(string.${name})"><value>${written(v)}</value></item>`);
  return [`<enum ${id} required="true">`, ...items, `</enum>`];
}

export const idOf = (p, suffix) => `Pol_${p.name}${suffix}`;

function admxPolicy(p, suffix) {
  const name = idOf(p, suffix);
  const category = `Cat_${p.category ?? "AtlasScreenShot"}${suffix}`;
  const on = suffix || p.since ? "Atlas_2_0_2" : "Atlas_1_2";
  const lines = [
    `<policy name="${name}" class="Both"`,
    `        displayName="$(string.${name})"`,
    `        explainText="$(string.${name}_Explain)"`,
    ...(p.fields ? [`        presentation="$(presentation.Pres_${p.name}${suffix})"`] : []),
    `        key="${KEY}${suffix ? "\\Recommended" : ""}"${p.fields ? "" : ` valueName="${p.name}"`}>`,
    `  <parentCategory ref="${category}" />`,
    `  <supportedOn ref="SUPPORTED_${on}" />`,
  ];
  if (p.fields) {
    lines.push("  <elements>", ...p.fields.flatMap(admxElement).map((l) => `    ${l}`), "  </elements>");
  } else {
    lines.push(`  <enabledValue><decimal value="1" /></enabledValue>`, `  <disabledValue><decimal value="0" /></disabledValue>`);
  }
  return [...lines, "</policy>"];
}

export function admx() {
  const category = (id, title, parent) => {
    const tag = `<category name="${id}" displayName="$(string.${title})" explainText="$(string.${title}_Explain)"`;
    return parent ? [`${tag}>`, `  <parentCategory ref="${parent}" />`, `</category>`] : [`${tag} />`];
  };
  const all = Object.keys(categories);
  const used = all.filter((c) => twins.some((p) => p.category === c));
  const indent = (lines) => lines.map((l) => `    ${l}`).join("\n");
  return `<?xml version="1.0" encoding="utf-8"?>
<!-- Atlas ScreenShot: written by tools/policies/generate.mjs. Change tools/policies/policies.mjs instead of this file. -->
<policyDefinitions xmlns:xsd="http://www.w3.org/2001/XMLSchema"
                   xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                   revision="${REVISION}"
                   schemaVersion="1.0"
                   xmlns="http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions">
  <policyNamespaces>
    <target prefix="atlasscreenshot" namespace="Jornada365.Policies.AtlasScreenShot" />
  </policyNamespaces>
  <resources minRequiredRevision="${REVISION}" />
  <supportedOn>
    <definitions>
${indent(Object.keys(words.versions).map((v) => `  <definition name="SUPPORTED_${v}" displayName="$(string.SUPPORTED_${v})" />`))}
    </definitions>
  </supportedOn>
  <categories>
${indent([
  ...category("Cat_AtlasScreenShot", "Cat_AtlasScreenShot"),
  ...all.flatMap((c) => category(`Cat_${c}`, `Cat_${c}`, "Cat_AtlasScreenShot")),
  ...category(`Cat_AtlasScreenShot${SUGGESTED}`, `Cat_AtlasScreenShot${SUGGESTED}`, "Cat_AtlasScreenShot"),
  ...used.flatMap((c) => category(`Cat_${c}${SUGGESTED}`, `Cat_${c}`, `Cat_AtlasScreenShot${SUGGESTED}`)),
])}
  </categories>
  <policies>
${[...policies.map((p) => admxPolicy(p, "")), ...twins.map((p) => admxPolicy(p, SUGGESTED))].map(indent).join("\n\n")}
  </policies>
</policyDefinitions>
`;
}

// ---- ADML ----------------------------------------------------------------------------------------------------------

/// How a policy is written in the registry, in one line.
function inRegistry(p, l) {
  if (!p.fields) return `${p.name} = 1 ${words.or[l]} 0 (REG_DWORD)`;
  const one = (f) => {
    if (f.kind === "text") return `${f.value} (REG_SZ)`;
    if (f.kind === "decimal") return `${f.value} = ${f.min}-${f.max} (REG_DWORD)`;
    if (f.kind === "boolean") return `${f.value} = 1 ${words.or[l]} 0 (REG_DWORD)`;
    return `${f.value} = ${f.items.map(([v]) => v).join(", ")} (${isNumber(f.items[0][0]) ? "REG_DWORD" : "REG_SZ"})`;
  };
  return p.fields.map(one).join("; ");
}

/// What Windows and Intune show beside the policy.
function explain(p, l, suggested) {
  const state = (name, s) => `${words[name][l]}: ${s}`;
  const about = suggested ? [words.suggestedNote[l], p.about[l]] : [p.about[l], ...(p.more ? [p.more[l]] : [])];
  const on = p.fields ? words.byFields[l] : suggested ? words.suggestedOn[l] : p.on[l];
  const off = p.fields ? words.likeUnset[l] : suggested ? words.suggestedOff[l] : p.off[l];
  const place = `${words.registry[l]}: ${KEY}${suggested ? "\\Recommended" : ""}, ${inRegistry(p, l)}`;
  return [
    ...about,
    "",
    state("enabled", on),
    state("disabled", off),
    state("unset", p.unset[l]),
    "",
    place,
  ].join("\n");
}

function presentation(p, l, suffix) {
  const field = (f) => {
    const id = `refId="El_${f.value}"`;
    const label = escape(f.label[l]);
    if (f.kind === "enum") return [`<dropdownList ${id} noSort="true" defaultItem="${f.first ?? 0}">${label}</dropdownList>`];
    if (f.kind === "decimal") return [`<decimalTextBox ${id} defaultValue="${f.start}" spinStep="1">${label}</decimalTextBox>`];
    if (f.kind === "boolean") return [`<checkBox ${id} defaultChecked="false">${label}</checkBox>`];
    const first = start(f, l);
    return [
      `<textBox ${id}>`,
      `  <label>${label}</label>`,
      ...(first ? [`  <defaultValue>${escape(first)}</defaultValue>`] : []),
      `</textBox>`,
    ];
  };
  return [`<presentation id="Pres_${p.name}${suffix}">`, ...p.fields.flatMap(field).map((x) => `  ${x}`), `</presentation>`];
}

export function adml(l) {
  const texts = new Map();
  const say = (id, s) => {
    if (texts.has(id) && texts.get(id) !== s) throw new Error(`${id} has two texts`);
    texts.set(id, s);
  };
  for (const [v, title] of Object.entries(words.versions)) say(`SUPPORTED_${v}`, title[l]);
  say("Cat_AtlasScreenShot", words.product[l]);
  say("Cat_AtlasScreenShot_Explain", words.productAbout[l]);
  for (const [c, { title, about }] of Object.entries(categories)) {
    say(`Cat_${c}`, title[l]);
    say(`Cat_${c}_Explain`, about[l]);
  }
  say(`Cat_AtlasScreenShot${SUGGESTED}`, words.suggested[l]);
  say(`Cat_AtlasScreenShot${SUGGESTED}_Explain`, words.suggestedAbout[l]);
  for (const p of policies) {
    say(`Pol_${p.name}`, p.title[l]);
    say(`Pol_${p.name}_Explain`, explain(p, l, false));
    for (const f of p.fields ?? []) for (const [, id, name] of f.items ?? []) say(id, name[l]);
  }
  for (const p of twins) {
    say(`Pol_${p.name}${SUGGESTED}`, `${p.title[l]} ${words.suggestedTitle[l]}`);
    say(`Pol_${p.name}${SUGGESTED}_Explain`, explain(p, l, true));
  }
  const pages = [
    ...policies.filter((p) => p.fields).map((p) => presentation(p, l, "")),
    ...twins.filter((p) => p.fields).map((p) => presentation(p, l, SUGGESTED)),
  ];
  return `<?xml version="1.0" encoding="utf-8"?>
<!-- Atlas ScreenShot: written by tools/policies/generate.mjs. Change tools/policies/policies.mjs instead of this file. -->
<policyDefinitionResources xmlns:xsd="http://www.w3.org/2001/XMLSchema"
                           xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                           revision="${REVISION}"
                           schemaVersion="1.0"
                           xmlns="http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions">
  <displayName>${escape(words.product[l])}</displayName>
  <description>${escape(words.file[l])}</description>
  <resources>
    <stringTable>
${[...texts].map(([id, s]) => `      <string id="${id}">${escape(s)}</string>`).join("\n")}
    </stringTable>
    <presentationTable>
${pages.map((lines) => lines.map((x) => `      ${x}`).join("\n")).join("\n")}
    </presentationTable>
  </resources>
</policyDefinitionResources>
`;
}
