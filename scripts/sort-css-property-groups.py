#!/usr/bin/env python3
import json
from pathlib import Path

root = Path(__file__).resolve().parent.parent
groups_path = root / "data/css-property-groups.json"
popularity_path = root / "data/css-popularity.json"
source = groups_path.read_text()
groups = json.loads(source)
popularity_scores = {
    entry["property_name"]: entry["day_percentage"]
    for entry in json.loads(popularity_path.read_text())
}

def popularity_score(entry):
    properties = entry.get("properties") or [entry["name"]]
    return max((popularity_scores.get(name, 0.0) for name in properties), default=0.0)

def object_spans(source):
    spans = []
    stack = []
    in_string = False
    escaped = False
    for index, char in enumerate(source):
        if in_string:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                in_string = False
            continue
        if char == '"':
            in_string = True
        elif char in "{[":
            stack.append((char, index))
        elif char in "}]":
            opener, start = stack.pop()
            if (opener, char) in (("{", "}"), ("[", "]")) and opener == "{":
                spans.append((start, index + 1))
    return spans

# Identify the object spans whose JSON contains an entry-level "name" followed
# by "status" or "values". The group's surrounding objects are excluded because
# they contain "entries", not those fields directly.
spans = object_spans(source)
entries = []
for start, end in spans:
    try:
        value = json.loads(source[start:end])
    except json.JSONDecodeError:
        continue
    if isinstance(value, dict) and "name" in value and ("status" in value or "values" in value):
        entries.append((start, end, value))

expected = sum(len(group["entries"]) for group in groups)
if len(entries) != expected:
    raise SystemExit(f"entry block count mismatch: {len(entries)} blocks, expected {expected}")

ordered = []
index = 0
for group in groups:
    count = len(group["entries"])
    group_entries = entries[index:index + count]
    index += count
    ranked = sorted(
        zip(group["entries"], group_entries),
        key=lambda item: popularity_score(item[0]),
        reverse=True,
    )
    ordered.extend(block for _, block in ranked)

replacement_texts = [source[block[0]:block[1]] for block in ordered]
replacements = list(zip(entries, replacement_texts))
temporary = source
for (start, end, _), replacement in reversed(replacements):
    temporary = temporary[:start] + replacement + temporary[end:]
groups_path.write_text(temporary)
