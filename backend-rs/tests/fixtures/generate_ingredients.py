"""
Writes ingredients.json: Django's outputs for category, parse_quantity,
combine_ingredients and parse_ingredient, which tests/ingredients.rs checks
the Rust port against.

Run from backend/ with its virtualenv:
    PYTHONPATH=. ./.venv/bin/python ../backend-rs/tests/fixtures/generate_ingredients.py
"""

import json
import random
import re
from pathlib import Path

from recipeyak import category, inflect
from recipeyak.api.base.decimal import fmt_decimal
from recipeyak.combine import Ingredient, combine_ingredients
from recipeyak.parsing import IncompatibleUnitError, parse_ingredient, parse_quantity

random.seed(1)
backend = Path(__file__).resolve().parents[3] / "backend" / "recipeyak"

# ingredient lines from the parser's tests and the scraper's saved pages
lines = set(re.findall(r'"([^"\n]{3,120})"', (backend / "parsing_test.py").read_text()))
for html in (backend / "scraper" / "test_data").glob("*.html"):
    for match in re.findall(r'"recipeIngredient"\s*:\s*\[(.*?)\]', html.read_text()):
        lines |= set(json.loads(f"[{match}]"))
parsed = []
for line in sorted(lines):
    try:
        parsed.append(parse_ingredient(line))
    except IndexError:  # parse_ingredient's bug with a trailing "(...)"
        pass
names = sorted({p.name for p in parsed if p.name} | {p.name.lower() for p in parsed if p.name})
quantities = sorted({p.quantity for p in parsed})

words = set()
for table in (inflect.singular_uninflected, inflect.singular_uncountable, inflect.singular_ie):
    words |= set(table)
words |= {w + "s" for w in inflect.singular_ie}
words |= set(inflect.singular_irregular) | set(inflect.singular_irregular.values())
for items in category._DEPARTMENT_MAPPING.values():
    for item in items:
        words |= set(item.replace("-", " ").split()) | {item}
for name in names:
    words |= set(name.split())
words |= {"mothers-in-law", "dogs'", "Tomatoes", "LEAVES", "wolves", "knives", "", "s"}
words = sorted(words)

numbers = ["1", "2", "3", "1/2", "1 1/2", "3/4", "0.25", "1.5", ".5", "2.", "10", "12", "0", "1/3", "2/3", "⅓", "1½", "¼", "16", "100.5", "1/0", "1/2/3", "4-5", "2 to 3", ""]
units = ["", "cup", "cups", "C", "tablespoon", "Tbsp", "T", "tsp", "t", "teaspoons", "oz", "ounce", "lb", "lbs", "pound", "g", "grams", "kg", "ml", "milliliters", "liter", "l", "quart", "gallon", "pinch", "dash", "some", "sprinkle", "large", "bag", "cans", "cloves"]
generated = [f"{n} {u}".strip() for n in numbers for u in units]
generated += [f"{a} + {b}" for a, b in [("1 cup", "2 tablespoons"), ("3 Tablespoon", "1 teaspoon"), ("1 lb", "4 oz"), ("1 bag", "2 bag"), ("1 cup", "2 oz"), ("1 bag", "1 box"), ("pinch", "1 tsp")]]
all_quantities = sorted(set(quantities) | set(generated))


def fmt(q):
    return {"quantity": fmt_decimal(q.quantity), "unit": q.unit.value, "unknown_unit": q.unknown_unit}


def parse(text):
    try:
        return fmt(parse_quantity(text))
    except IncompatibleUnitError:
        return "incompatible"
    except Exception as e:  # 1/0, 1/2/3: Django 500s, Rust treats as unparseable
        return f"error: {type(e).__name__}"


combos = []
# 1/0 and 1/2/3 make Django 500, where Rust uses 1, so they're left out here
crashes = ("1/0", "1/2/3")
pool = [(p.quantity, p.name) for p in parsed if p.name] + [
    (q, n) for q in generated if not q.startswith(crashes) for n in ("egg", "eggs", "flour", "Kosher salt")
]
for _ in range(400):
    group = random.sample(pool, random.randint(1, 12))
    try:
        result = combine_ingredients([Ingredient(quantity=q, name=n) for q, n in group])
        out = {name: [fmt(q) for q in qs] for name, qs in result.items()}
    except IncompatibleUnitError:
        out = "incompatible"
    except Exception as e:
        out = f"error: {type(e).__name__}"
    combos.append({"ingredients": group, "result": out})

csv = (backend.parent / "ingredients.csv").read_text().splitlines()[1:]
suffixes = ["", ", chopped", " (optional)", ", for serving (optional)", " or 1 cup water", ", fresh, or frozen"]
ingredient_lines = lines | {
    f"{random.choice(quantities + generated)} {name}{random.choice(suffixes)}".strip()
    for name in random.sample(csv, 600)
}


def split(text):
    try:
        p = parse_ingredient(text)
        return [p.quantity, p.name, p.description, p.optional]
    except IndexError:  # its bug with a trailing "(...)"
        return None


fixture = {
    "category": {n: category.category(n) for n in sorted(set(names) | set(words))},
    "parse_quantity": {q: parse(q) for q in all_quantities},
    "fmt_decimal": {
        d: fmt_decimal(__import__("decimal").Decimal(d))
        for d in ["10.0001", "100.0004", "2.9999", "1.0005", "1.0015", "0.3333333", "0.5", "1", "12", "1.25", "20.0003", "0.142857142857", "1.00049999", "2.5", "3.5", "0.1", "0.0001", "999.9995", "123.456789", "1.0025", "2.0045", "3.0015", "1.000000005", "1.0000000150"]
    },
    "combine": combos,
    "parse_ingredient": {line: split(line) for line in sorted(ingredient_lines)},
}
out = Path(__file__).with_name("ingredients.json")
out.write_text(json.dumps(fixture, ensure_ascii=False, indent=1, sort_keys=False) + "\n")
print(f"wrote {out}: {len(fixture['category'])} names, {len(fixture['parse_quantity'])} quantities, {len(combos)} combinations")
