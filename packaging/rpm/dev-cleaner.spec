Name:           dev-cleaner
Version:        %{devcleaner_version}
Release:        1%{?dist}
Summary:        Nettoyage interactif des artefacts de développement
License:        MIT
URL:            https://github.com/Betzalel75/dev-cleaner

Requires:       glibc
Requires:       fontconfig
Requires:       freetype
Requires:       libX11
Requires:       libX11-xcb
Requires:       libxkbcommon
Requires:       libxkbcommon-x11
Requires:       libxcb

%description
Application Rust + Slint qui détecte et supprime les artefacts de build
(caches, node_modules, target…) dans les répertoires de développement.
Interface graphique légère, 100 % locale, avec simulation et exclusions.

%install
install -Dm755 %{devcleaner_binary} %{buildroot}%{_bindir}/dev-cleaner
install -Dm644 %{devcleaner_root}/packaging/linux/io.github.betzalel75.DevCleaner.desktop %{buildroot}%{_datadir}/applications/io.github.betzalel75.DevCleaner.desktop
install -Dm644 %{devcleaner_root}/packaging/linux/io.github.betzalel75.DevCleaner.metainfo.xml %{buildroot}%{_datadir}/metainfo/io.github.betzalel75.DevCleaner.metainfo.xml
install -Dm644 %{devcleaner_root}/packaging/linux/io.github.betzalel75.DevCleaner.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.betzalel75.DevCleaner.svg
for size in 16 32 48 64 128 256 512; do
    install -Dm644 %{devcleaner_root}/packaging/linux/icons/hicolor/${size}x${size}/apps/io.github.betzalel75.DevCleaner.png \
        %{buildroot}%{_datadir}/icons/hicolor/${size}x${size}/apps/io.github.betzalel75.DevCleaner.png
done

%files
%{_bindir}/dev-cleaner
%{_datadir}/applications/io.github.betzalel75.DevCleaner.desktop
%{_datadir}/metainfo/io.github.betzalel75.DevCleaner.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.betzalel75.DevCleaner.svg
%{_datadir}/icons/hicolor/16x16/apps/io.github.betzalel75.DevCleaner.png
%{_datadir}/icons/hicolor/32x32/apps/io.github.betzalel75.DevCleaner.png
%{_datadir}/icons/hicolor/48x48/apps/io.github.betzalel75.DevCleaner.png
%{_datadir}/icons/hicolor/64x64/apps/io.github.betzalel75.DevCleaner.png
%{_datadir}/icons/hicolor/128x128/apps/io.github.betzalel75.DevCleaner.png
%{_datadir}/icons/hicolor/256x256/apps/io.github.betzalel75.DevCleaner.png
%{_datadir}/icons/hicolor/512x512/apps/io.github.betzalel75.DevCleaner.png
