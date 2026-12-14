# HyprPilot documentation portal

The portal is generated from `docs/manual/`, the shared SVGs in `docs/assets/`,
and the live Rust source tree. It is dependency-free and works as a static site.

```bash
# Generate docs/site/ for local preview
python3 docs/site_gen/gen_site.py
python3 -m http.server 8081 --bind 127.0.0.1 --directory docs/site

# Build in a temporary directory and validate generated local links
python3 docs/site_gen/gen_site.py --check
```

The generator includes manual and code-reference chapters, a searchable symbol
index, anchored syntax-highlighted source pages, responsive navigation, theme
switching, a mobile sidebar, keyboard search (`/`), table-of-contents tracking,
copyable code blocks, and step-through architecture diagrams. The site uses
custom CSS and vanilla JavaScript; it has no CDN or runtime package dependency.

`server/Dockerfile` generates the same site during the container build and
serves it at `/docs/`. To test the server outside Docker, generate `docs/site/`
first; the server reads that directory by default. Set `HYPRPILOT_DOCS_DIR` to
override the static-site location.
