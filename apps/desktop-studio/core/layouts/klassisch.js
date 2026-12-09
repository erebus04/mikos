// Layout "Klassisch"
// Eine Leiste unten über die volle Breite, wie bei Plasma üblich.
// @START_ICON@ ersetzt Desktop Studio beim Anwenden (core/src/layout.rs).

panels().forEach(function (p) { p.remove(); });

var bar = new Panel;
bar.location = "bottom";
bar.height = 44;
bar.lengthMode = "fill";
bar.hiding = "none";
bar.floating = true;

var menu = bar.addWidget("org.kde.plasma.kickoff");
menu.currentConfigGroup = ["General"];
menu.writeConfig("icon", "@START_ICON@");

bar.addWidget("org.kde.plasma.pager");

var tasks = bar.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", "preferred://filemanager,preferred://browser,applications:org.kde.konsole.desktop,applications:systemsettings.desktop");

bar.addWidget("org.kde.plasma.marginsseparator");
bar.addWidget("org.kde.plasma.systemtray");
bar.addWidget("org.kde.plasma.digitalclock");
bar.addWidget("org.kde.plasma.showdesktop");
