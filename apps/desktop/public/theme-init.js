// Runs before React so the first paint already uses the saved theme.
try {
  var theme = localStorage.getItem("forgetag-theme") || "system";
  if (theme === "system") {
    theme = matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  document.documentElement.dataset.theme = theme;
} catch (error) {
  document.documentElement.dataset.theme = "dark";
}
