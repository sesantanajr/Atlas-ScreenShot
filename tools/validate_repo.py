#!/usr/bin/env python3
"""Fast pre-push validator for Atlas ScreenShot (JSON localization parity, ADMX/ADML cross-refs, XAML XML & keys)."""
from __future__ import annotations

import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
ERRORS: list[str] = []


def check_localization() -> None:
    res_dir = REPO / "src" / "AtlasScreenShot" / "Resources"
    langs = ["pt-BR", "es-ES", "en-US"]
    loaded: dict[str, dict[str, str]] = {}
    for lang in langs:
        p = res_dir / f"Strings.{lang}.json"
        if not p.exists():
            ERRORS.append(f"Missing localization file: {p}")
            continue
        data = json.loads(p.read_text(encoding="utf-8"))
        loaded[lang] = data

    if len(loaded) != 3:
        return

    base = set(loaded["pt-BR"].keys())
    for lang in ("es-ES", "en-US"):
        cur = set(loaded[lang].keys())
        missing = sorted(base - cur)
        extra = sorted(cur - base)
        if missing:
            ERRORS.append(f"{lang} missing keys: {missing}")
        if extra:
            ERRORS.append(f"{lang} extra keys: {extra}")

    ph_rx = re.compile(r"\{\d+\}")
    for k in sorted(base):
        p0 = sorted(ph_rx.findall(loaded["pt-BR"][k]))
        for lang in ("es-ES", "en-US"):
            if k in loaded[lang]:
                p1 = sorted(ph_rx.findall(loaded[lang][k]))
                if p0 != p1:
                    ERRORS.append(f"Placeholder mismatch for key '{k}' in {lang}: {p0} vs {p1}")

    # Guard UI strings invariant tested in StabilityAndUiTests.UpdatesUi_Labels_DoNotIncludeIntune
    for key in ("Nav_UpdatesIntune", "Updates_Title", "Updates_Subtitle", "Intune_CardTitle", "Intune_CardSubtitle"):
        for lang, data in loaded.items():
            if "intune" in data.get(key, "").lower():
                ERRORS.append(f"Localization key '{key}' in {lang} must not contain 'Intune'")

    # Verify every {l:T Key} in XAML exists in Strings.pt-BR.json
    xaml_ref_rx = re.compile(r"\{l:T\s+([A-Za-z0-9_]+)\}")
    for xaml in (REPO / "src" / "AtlasScreenShot").rglob("*.xaml"):
        text = xaml.read_text(encoding="utf-8")
        for ref in xaml_ref_rx.findall(text):
            if ref not in base:
                ERRORS.append(f"Unknown localization key '{{l:T {ref}}}' in {xaml.relative_to(REPO)}")


def check_admx() -> None:
    admx_path = REPO / "packaging" / "admx" / "AtlasScreenShot.admx"
    raw = admx_path.read_text(encoding="utf-8")
    root = ET.fromstring(raw)
    ns = {"p": "http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions"}

    rev_rx = re.compile(r"^[0-9]{1,4}\.[0-9]{1,5}$")
    admx_rev = root.attrib.get("revision", "")
    if not rev_rx.match(admx_rev):
        ERRORS.append(f"ADMX revision '{admx_rev}' violates Intune XSD versionType ([0-9]{{1,4}}\\.[0-9]{{1,5}})")

    policies = root.findall(".//p:policy", ns)
    if len(policies) < 49:
        ERRORS.append(f"Expected >= 49 ADMX policies (UpdateChannel removed in v1.2.6), found {len(policies)}")
    if any(pol.attrib.get("name") == "Pol_UpdateChannel" for pol in policies):
        ERRORS.append("Pol_UpdateChannel is obsolete since v1.2.6 (stable releases only)")

    for pol in policies:
        key = pol.attrib.get("key", "")
        if not key.lower().startswith(r"software\policies\atlasscreenshot"):
            ERRORS.append(f"ADMX policy {pol.attrib.get('name')} uses invalid key '{key}'")

    str_refs = set(re.findall(r"\$\(string\.([A-Za-z0-9_]+)\)", raw))
    pres_refs = set(re.findall(r"\$\(presentation\.([A-Za-z0-9_]+)\)", raw))

    # Map presentation -> element ids defined in ADMX
    pol_elements: dict[str, set[str]] = {}
    for pol in policies:
        pres_attr = pol.attrib.get("presentation", "")
        m = re.match(r"\$\(presentation\.([A-Za-z0-9_]+)\)", pres_attr)
        elems = pol.find("p:elements", ns)
        if elems is not None and not m:
            ERRORS.append(f"Policy {pol.attrib.get('name')} has <elements> without presentation attribute")
        if m and elems is not None:
            pol_elements[m.group(1)] = {child.attrib.get("id", "") for child in elems}

    for lang in ("pt-BR", "es-ES", "en-US"):
        adml_path = REPO / "packaging" / "admx" / lang / "AtlasScreenShot.adml"
        if not adml_path.exists():
            ERRORS.append(f"Missing ADML: {adml_path}")
            continue
        adml_root = ET.fromstring(adml_path.read_text(encoding="utf-8"))
        adml_rev = adml_root.attrib.get("revision", "")
        if adml_rev != admx_rev:
            ERRORS.append(f"ADML {lang} revision '{adml_rev}' does not match ADMX revision '{admx_rev}'")
        strings = {el.attrib.get("id", "") for el in adml_root.findall(".//p:string", ns)}
        pres_nodes = {el.attrib.get("id", ""): el for el in adml_root.findall(".//p:presentation", ns)}

        for s in sorted(str_refs - strings):
            ERRORS.append(f"ADML {lang} missing string id '{s}'")
        for pr in sorted(pres_refs - set(pres_nodes.keys())):
            ERRORS.append(f"ADML {lang} missing presentation id '{pr}'")
        for pid, elem_ids in pol_elements.items():
            if pid not in pres_nodes:
                continue
            ref_ids = {c.attrib.get("refId", "") for c in pres_nodes[pid] if "refId" in c.attrib}
            missing_refs = elem_ids - ref_ids
            if missing_refs:
                ERRORS.append(f"ADML {lang} presentation '{pid}' missing refId(s): {sorted(missing_refs)}")


def check_xaml_and_wix() -> None:
    xml_targets = (
        list((REPO / "src" / "AtlasScreenShot").rglob("*.xaml"))
        + [REPO / "packaging" / "msi" / "AtlasScreenShot.wxs"]
        + list((REPO / "docs" / "assets").glob("*.svg"))
    )
    for path in xml_targets:
        try:
            ET.fromstring(path.read_text(encoding="utf-8"))
        except ET.ParseError as exc:
            ERRORS.append(f"XML parse error in {path.relative_to(REPO)}: {exc}")

    # Verify Dark.xaml and Light.xaml define identical resource keys
    dark = ET.fromstring((REPO / "src" / "AtlasScreenShot" / "Themes" / "Dark.xaml").read_text(encoding="utf-8"))
    light = ET.fromstring((REPO / "src" / "AtlasScreenShot" / "Themes" / "Light.xaml").read_text(encoding="utf-8"))
    x_key = "{http://schemas.microsoft.com/winfx/2006/xaml}Key"
    d_keys = {el.attrib.get(x_key) for el in dark if x_key in el.attrib}
    l_keys = {el.attrib.get(x_key) for el in light if x_key in el.attrib}
    if d_keys != l_keys:
        ERRORS.append(f"Theme key mismatch: Dark-Light={sorted(d_keys - l_keys)}, Light-Dark={sorted(l_keys - d_keys)}")


def main() -> int:
    check_localization()
    check_admx()
    check_xaml_and_wix()
    if ERRORS:
        print("VALIDATION FAILED:", file=sys.stderr)
        for err in ERRORS:
            print("  -", err, file=sys.stderr)
        return 1
    print("OK: 3 languages in sync, ADMX/ADML valid, XAML valid")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
