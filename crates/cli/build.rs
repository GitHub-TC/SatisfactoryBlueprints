// Dateiicon, Versionsblock und Ablaufplan für die Windows-Programmdatei.
// Ohne diesen Schritt hätte die .exe keinen Ressourcen-Abschnitt: in der Ablage erschiene
// das allgemeine Symbol statt des SbpUpDowngrade-Icons, und der Datei-Eigenschaften-Dialog
// bliebe leer. Der Helfer steckt in der eigenen Crate `crates\winres`.
fn main() {
    sbp_winres::bau_ressourcen(
        "sbpupdowngrade.exe",
        "Blueprint-Werkzeug für Satisfactory (Kommandozeile)",
        "Blueprint tool for Satisfactory (command line)",
    );
}
