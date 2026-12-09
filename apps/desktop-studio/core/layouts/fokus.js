// Layout "Fokus"
// Schmale Leiste oben (Menü, Arbeitsflächen, Uhr mittig, Systemabschnitt), Dock unten blendet sich aus.
// Lässt Fenstern die volle Höhe – gedacht für sehr breite Bildschirme.
// @START_ICON@ ersetzt Desktop Studio beim Anwenden (core/src/layout.rs).

panels().forEach(function (p) { p.remove(); });

var top = new Panel;
top.location = "top";
top.height = 30;
top.hiding = "none";
top.floating = false;

var menu = top.addWidget("org.kde.plasma.kickoff");
menu.currentConfigGroup = ["General"];
menu.writeConfig("icon", "@START_ICON@");

top.addWidget("org.kde.plasma.pager");
top.addWidget("org.kde.plasma.panelspacer");

var clock = top.addWidget("org.kde.plasma.digitalclock");
clock.currentConfigGroup = ["Appearance"];
clock.writeConfig("showDate", "true");
clock.writeConfig("dateFormat", "isoDate");

top.addWidget("org.kde.plasma.panelspacer");
top.addWidget("org.kde.plasma.systemtray");

var dock = new Panel;
dock.location = "bottom";
dock.height = 56;
dock.lengthMode = "fit";
dock.alignment = "center";
dock.hiding = "autohide";
dock.floating = true;

var tasks = dock.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", "preferred://filemanager,preferred://browser,applications:org.kde.konsole.desktop,applications:systemsettings.desktop");
