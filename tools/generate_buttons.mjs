// Draws the buttons of the README and of the wiki in docs/assets: node tools/generate_buttons.mjs
// They have no version number, so a new release does not need new pictures.
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const folder = fileURLToPath(new URL("../docs/assets/", import.meta.url));

const buttons = {
  "download-msi": {
    fill: ["#5B8CFF", "#4F6BF6", "#6D3FF0"], rim: "#A8BCFF", ink: "#FFFFFF", soft: "#DCE6FF",
    icon: "M40 27v19m-7.5-7.5L40 46l7.5-7.5M29 50v4h22v-4",
    text: {
      "pt-BR": ["Baixar para Windows", "Windows 10 e 11, 64 bits  ·  2 MB"],
      en: ["Download for Windows", "Windows 10 and 11, 64-bit  ·  2 MB"],
      es: ["Descargar para Windows", "Windows 10 y 11, 64 bits  ·  2 MB"],
    },
  },
  "download-admx": {
    fill: ["#1D2233", "#171B29", "#121520"], rim: "#4B5677", ink: "#F8FAFC", soft: "#AEB9D6",
    icon: "M40 26l12 4.5v8c0 7.5-5 13-12 15.5-7-2.5-12-8-12-15.5v-8zM35 40l3.6 3.6 6.6-6.8",
    text: {
      "pt-BR": ["Para empresas", "MSI, Intune e 49 políticas ADMX"],
      en: ["For companies", "MSI, Intune and 49 ADMX policies"],
      es: ["Para empresas", "MSI, Intune y 49 directivas ADMX"],
    },
  },
  "open-wiki": {
    fill: ["#1D2233", "#171B29", "#121520"], rim: "#4B5677", ink: "#F8FAFC", soft: "#AEB9D6",
    icon: "M29 29h8a4 4 0 0 1 4 4v18a3 3 0 0 0-3-3h-9zM51 29h-8a4 4 0 0 0-4 4v18a3 3 0 0 1 3-3h9z",
    text: {
      "pt-BR": ["Manual", "Guias passo a passo na wiki"],
      en: ["Manual", "Step by step guides in the wiki"],
      es: ["Manual", "Guías paso a paso en la wiki"],
    },
  },
};

for (const [name, b] of Object.entries(buttons)) {
  for (const [language, [title, line]] of Object.entries(b.text)) {
    const w = 316;
    writeFileSync(`${folder}${name}-${language}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="80" viewBox="0 0 ${w} 80" role="img" aria-labelledby="t d">
  <title id="t">${title}</title>
  <desc id="d">${line}</desc>
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="${b.fill[0]}"/>
      <stop offset="0.5" stop-color="${b.fill[1]}"/>
      <stop offset="1" stop-color="${b.fill[2]}"/>
    </linearGradient>
  </defs>
  <rect x="1" y="1" width="${w - 2}" height="78" rx="17" fill="url(#bg)" stroke="${b.rim}" stroke-opacity="0.6" stroke-width="1.2"/>
  <rect x="16" y="16" width="48" height="48" rx="13" fill="#FFFFFF" fill-opacity="0.13"/>
  <path d="${b.icon}" fill="none" stroke="${b.ink}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
  <g font-family="Segoe UI,Inter,Arial,sans-serif">
    <text x="79" y="36" fill="${b.ink}" font-size="16.5" font-weight="700">${title}</text>
    <text x="79" y="56" fill="${b.soft}" font-size="12.5" font-weight="500">${line}</text>
  </g>
</svg>
`);
  }
}
