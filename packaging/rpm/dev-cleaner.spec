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
install -Dm644 %{devcleaner_root}/packaging/linux/dev-cleaner.desktop %{buildroot}%{_datadir}/applications/dev-cleaner.desktop
install -Dm644 %{devcleaner_root}/packaging/linux/dev-cleaner.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/dev-cleaner.svg
for size in 16 32 48 64 128 256 512; do
    install -Dm644 %{devcleaner_root}/packaging/linux/icons/hicolor/${size}x${size}/apps/dev-cleaner.png \
        %{buildroot}%{_datadir}/icons/hicolor/${size}x${size}/apps/dev-cleaner.png
done

%files
%{_bindir}/dev-cleaner
%{_datadir}/applications/dev-cleaner.desktop
%{_datadir}/icons/hicolor/scalable/apps/dev-cleaner.svg
%{_datadir}/icons/hicolor/16x16/apps/dev-cleaner.png
%{_datadir}/icons/hicolor/32x32/apps/dev-cleaner.png
%{_datadir}/icons/hicolor/48x48/apps/dev-cleaner.png
%{_datadir}/icons/hicolor/64x64/apps/dev-cleaner.png
%{_datadir}/icons/hicolor/128x128/apps/dev-cleaner.png
%{_datadir}/icons/hicolor/256x256/apps/dev-cleaner.png
%{_datadir}/icons/hicolor/512x512/apps/dev-cleaner.png
