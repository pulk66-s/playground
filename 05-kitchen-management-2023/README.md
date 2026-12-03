# Kitchen management desktop app (2023)

A prototype desktop application in **Rust** with **GTK 4** (`gtk4-rs`) to see what is in
the fridge. The food inventory lives in a **Notion** database; the app queries the
Notion REST API with `reqwest` (blocking), parses the JSON with `serde_json`, and shows
the items in a table inside a notebook (tabbed) window.

- **Language / stack:** Rust 2021, gtk4 0.5 (feature `v4_6`), reqwest 0.11, serde_json
- **Period:** 3 to 7 January 2023
- **Status:** prototype — one menu ("fridge content") implemented

## Structure

```text
Rust/GTK/kitchen_mgt_gtk_v1/src/
├── main.rs              # create the GTK application, build the UI, run
├── objects/             # thin wrappers around GTK widgets (window, notebook, buttons, tables)
├── app/                 # UI assembly, menus (fridge), CSS loading, domain objects (Food)
└── api/requests/        # generic GET/POST helpers + Notion client (database query)
```

The design separates reusable widget wrappers (`objects/`) from application screens
(`app/menus/`) and from the data source (`api/`), so another backend could replace Notion.
`test.json` is a sample Notion API response used during development.

## Building

Requires the GTK 4 development libraries (e.g. `libgtk-4-dev` on Debian/Ubuntu).

```bash
cd Rust/GTK/kitchen_mgt_gtk_v1
cargo run
```

To fetch real data you need your own Notion integration token and a database shared
with that integration; the token should come from your local configuration (for example
an environment variable), never from the source tree.
