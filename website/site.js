// Swap GIFs for the live player. Without scripts the GIFs stay.
// Each .screen has data-player (a circuit PNG), data-speed (steps per second),
// and data-autoplay to start at once; others get a Play button.
//
// circuits.js (made by build.sh) holds each circuit as base64, so circuits go
// inside the link (#png=) and need no fetching: that works from the disk too.
const circuits = window.resoCircuits || {};

// The part of a link that loads a circuit: from the link itself, or else by URL.
function load(path) {
  const name = path.replace(/^.*\//, "").replace(/\.png$/, "");
  return circuits[path]
    ? { query: "", hash: "#png=" + circuits[path] + "&name=" + name }
    : { query: "src=../" + path, hash: "" };
}

for (const link of document.querySelectorAll("a[data-circuit]")) {
  const { query, hash } = load(link.dataset.circuit);
  link.href = "editor/index.html" + (query ? "?" + query : "") + hash;
}

for (const screen of document.querySelectorAll(".screen[data-player]")) {
  const live = () => {
    const { query, hash } = load(screen.dataset.player);
    const options = "autoplay=1&controls=1&speed=" + (screen.dataset.speed || "8");
    const frame = document.createElement("iframe");
    frame.src = "player/index.html?" + options + (query ? "&" + query : "") + hash;
    frame.title = screen.querySelector("img")?.alt || "Reso circuit";
    screen.replaceChildren(frame);
  };
  if ("autoplay" in screen.dataset) {
    live();
  } else {
    const play = document.createElement("button");
    play.className = "button primary run";
    play.textContent = "Play";
    play.addEventListener("click", live);
    screen.append(play);
  }
}
