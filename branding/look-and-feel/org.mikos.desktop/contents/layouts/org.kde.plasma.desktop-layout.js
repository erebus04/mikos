// MikOS-Standardlayout: eine schwebende Leiste unten, passt auf jede Bildschirmgröße.
// Weitere Layouts (z. B. für 5120x1440) bringt MikOS Cockpit mit.

var bar = new Panel;
bar.location = "bottom";
bar.height = 44;
bar.lengthMode = "fill";
bar.hiding = "none";
bar.floating = true;

var start = bar.addWidget("org.kde.plasma.kickoff");
start.currentConfigGroup = ["General"];
start.writeConfig("icon", "mikos-logo");

bar.addWidget("org.kde.plasma.pager");

var tasks = bar.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", "preferred://filemanager,preferred://browser,applications:org.kde.konsole.desktop,applications:systemsettings.desktop");

bar.addWidget("org.kde.plasma.marginsseparator");
bar.addWidget("org.kde.plasma.systemtray");
bar.addWidget("org.kde.plasma.digitalclock");
bar.addWidget("org.kde.plasma.showdesktop");

var all = desktops();
for (var i = 0; i < all.length; i++) {
    var d = all[i];
    d.wallpaperPlugin = "org.kde.image";
    d.currentConfigGroup = ["Wallpaper", "org.kde.image", "General"];
    d.writeConfig("Image", "file:///usr/share/wallpapers/MikOS-Gipfel-Tag-und-Nacht/");
}
