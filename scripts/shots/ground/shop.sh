#!/bin/sh
set -eu
place="${1:?usage: shop.sh <empty folder>}"
home="$place/home"
shop="$place/shop"
mkdir -p "$home/.local/bin" "$shop/lib" "$shop/test" "$shop/.claude/agents" "$shop/.claude/skills/release"

cat > "$home/.local/bin/claude" <<'CLAUDE'
#!/bin/sh
case "$1" in
--version) echo "2.1.200 (Claude Code)" ;;
auth) echo '{"loggedIn":true,"authMethod":"claude.ai","subscriptionType":"max"}' ;;
esac
CLAUDE
chmod 755 "$home/.local/bin/claude"
printf 'PS1="shop %%%% "\n' > "$home/.zshrc"

cd "$shop"
in_shop() {
  HOME="$home" XDG_CONFIG_HOME="$home/.config" GIT_CONFIG_NOSYSTEM=1 \
    git -c user.name=Demo -c user.email=demo@example.com "$@"
}

cat > README.md <<'TEXT'
# Shop

A small invented shop: prices, a cart and its total.
TEXT
cat > package.json <<'TEXT'
{ "name": "shop", "scripts": { "test": "node --test" } }
TEXT
cat > tsconfig.json <<'TEXT'
{ "compilerOptions": { "strict": true } }
TEXT
cat > lib/price.ts <<'TEXT'
export type Price = { cents: number; currency: "EUR" };

export function written(price: Price): string {
  return `${(price.cents / 100).toFixed(2)} ${price.currency}`;
}
TEXT
cat > lib/cart.ts <<'TEXT'
import { Price } from "./price";

export type Line = { name: string; price: Price; count: number };

export class Cart {
  private lines: Line[] = [];

  add(line: Line): void {
    this.lines.push(line);
  }

  all(): readonly Line[] {
    return this.lines;
  }
}
TEXT
cat > lib/total.ts <<'TEXT'
import { Cart } from "./cart";
import { Price } from "./price";

export function total(cart: Cart): Price {
  const cents = cart
    .all()
    .reduce((sum, line) => sum + line.price.cents * line.count, 0);
  return { cents, currency: "EUR" };
}
TEXT
cat > test/total.test.ts <<'TEXT'
import { total } from "../lib/total";
import { Cart } from "../lib/cart";

const cart = new Cart();
cart.add({ name: "tea", price: { cents: 350, currency: "EUR" }, count: 2 });
console.assert(total(cart).cents === 700);
TEXT
cat > .claude/agents/qa.md <<'TEXT'
---
name: qa
description: Walks through the shop and says what broke.
---

Open the cart and check the total.
TEXT
cat > .claude/skills/release/SKILL.md <<'TEXT'
---
name: release
description: Writes what changed since the last release.
---

List the commits and group them.
TEXT

in_shop init -q -b main
in_shop add -A
in_shop commit -q -m "a shop with a cart"
in_shop checkout -q -b round-prices
perl -pi -e 's/toFixed\(2\)/toFixed(0)/' lib/price.ts
in_shop commit -q -am "prices without cents"
in_shop checkout -q main
perl -pi -e 's/\$\{price\.currency\}/EUR/' lib/price.ts
in_shop commit -q -am "one currency"
in_shop merge -q round-prices >/dev/null 2>&1 || true
printf '\nexport const EMPTY = 0;\n' >> lib/total.ts
