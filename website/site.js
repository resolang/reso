// Swap GIFs for the live player. Without scripts the GIFs stay.
// Each .screen has data-player (a circuit PNG), data-speed (steps per second),
// and data-autoplay to start at once; others get a Play button.
for (const screen of document.querySelectorAll(".screen[data-player]")) {
  const live = () => {
    const src = new URLSearchParams({
      src: "../" + screen.dataset.player,
      autoplay: "1",
      speed: screen.dataset.speed || "8",
      controls: "1",
    });
    const frame = document.createElement("iframe");
    frame.src = "player/?" + src;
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
