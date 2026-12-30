"""Trunk post-build hook: make the built page work without a server.

Trunk's page loads the app as an ES module and fetches the .wasm, and browsers
allow neither on file:// pages. This rewrites the page to load the app with
plain <script> tags (the JS is built with data-bindgen-target="no-modules"),
and adds <name>_bg.wasm.js, the .wasm as base64 in a script, which the page
uses only when it's opened from a file. Over http(s) it fetches the .wasm.
"""
import base64
import os
import re
import sys
from pathlib import Path

staging = Path(os.environ["TRUNK_STAGING_DIR"])
page = staging / "index.html"
html = page.read_text()

loader = re.search(r'<script type="module"[^>]*>.*?</script>\s*', html, re.S)
if loader is None:
    sys.exit("static_page.py: no module loader in index.html (did trunk change its output?)")
js = re.search(r"from '\./([^']+\.js)'", loader.group(0)).group(1)
wasm = re.search(r"module_or_path: '\./([^']+\.wasm)'", loader.group(0)).group(1)

html = html.replace(loader.group(0), "")
# The preloads are for the module and the fetch, which are gone.
html = re.sub(r'<link rel="(?:modulepreload|preload)"[^>]*>', "", html)

wasm_js = wasm + ".js"
(staging / wasm_js).write_text(
    "// The app's .wasm as base64, for pages opened from a file (see static_page.py).\n"
    "window.resoWasm = \"" + base64.b64encode((staging / wasm).read_bytes()).decode() + "\";\n"
)

boot = f"""<script src="./{js}"></script>
<script>
  // Start the app. Pages opened from a file can't fetch the .wasm, so there it
  // comes from {wasm_js} instead.
  (function () {{
    function start(wasm) {{
      wasm_bindgen({{ module_or_path: wasm }}).catch(function (e) {{
        var p = document.querySelector("#loading p");
        if (p) p.textContent = "Could not start: " + e;
        var bar = document.querySelector("#loading img");
        if (bar) bar.remove();
      }});
    }}
    if (location.protocol !== "file:") return start("./{wasm}");
    var s = document.createElement("script");
    s.src = "./{wasm_js}";
    s.onload = function () {{
      var text = atob(window.resoWasm), bytes = new Uint8Array(text.length);
      for (var i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
      delete window.resoWasm;
      start(bytes);
    }};
    document.head.appendChild(s);
  }})();
</script>
"""
html = html.replace("</body>", boot + "</body>")
page.write_text(html)
