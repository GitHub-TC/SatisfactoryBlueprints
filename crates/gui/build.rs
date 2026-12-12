// Dateiicon, Versionsblock und Ablaufplan für die Windows-Oberfläche.
// Dasselbe Icon wie die C#-Fassung (`assets\SbpUpDowngrade.ico`), dasselbe Verfahren wie in
// `crates\cli\build.rs`. Das Fenstericon selbst kommt unabhängig davon aus `src\icon.rs`.
fn main() {
    sbp_winres::bau_ressourcen(
        "sbpupdowngrade-gui.exe",
        "Blueprint-Werkzeug für Satisfactory (Oberfläche)",
        "Blueprint tool for Satisfactory (graphical interface)",
    );
}
