# Construction locale des paquets, sans attendre la CI GitHub.
# Usage : make <cible> [VERSION=x.y.z]

SHELL := /bin/bash
CARGO ?= cargo
VERSION ?= $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
BUILD_SCRIPT := packaging/build.sh
APP_ID := io.github.betzelal75.DevCleaner
APPIMAGE_TOOLS := .tools/appimage

.PHONY: help all build binary run test deb rpm appimage flatpak install-flatpak clean

help:
	@printf '%s\n' \
		'Cibles disponibles :' \
		'  make build            Compile le binaire release (target/release/dev-cleaner)' \
		'  make run              Lance l’application en mode développement (cargo run)' \
		'  make test             Lance les tests Rust' \
		'  make deb              Construit le paquet DEB dans dist/' \
		'  make rpm              Construit le paquet RPM dans dist/' \
		'  make appimage         Construit l’AppImage dans dist/ (outils téléchargés si absents)' \
		'  make flatpak          Construit le Flatpak dans dist/' \
		'  make install-flatpak  Construit puis installe le Flatpak pour l’utilisateur' \
		'  make all              Construit le binaire et tous les paquets' \
		'  make clean            Supprime dist/, .flatpak-builder/ et target/'

all: build deb rpm appimage flatpak

build:
	$(CARGO) build --release --locked

binary: build

run:
	$(CARGO) run --locked

test:
	$(CARGO) test --locked

deb: build
	$(BUILD_SCRIPT) deb "$(VERSION)"

rpm: build
	$(BUILD_SCRIPT) rpm "$(VERSION)"

appimage: build $(APPIMAGE_TOOLS)/appimagetool $(APPIMAGE_TOOLS)/linuxdeploy
	PATH="$(CURDIR)/$(APPIMAGE_TOOLS):$$PATH" $(BUILD_SCRIPT) appimage "$(VERSION)"

$(APPIMAGE_TOOLS)/appimagetool:
	mkdir -p $(APPIMAGE_TOOLS)
	curl -fsSL --retry 3 -o $@.tmp \
		https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage \
		|| curl -fsSL --retry 3 -o $@.tmp \
		https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
	chmod +x $@.tmp
	mv $@.tmp $@

$(APPIMAGE_TOOLS)/linuxdeploy:
	mkdir -p $(APPIMAGE_TOOLS)
	curl -fsSL --retry 3 -o $@.tmp \
		https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
	chmod +x $@.tmp
	mv $@.tmp $@

flatpak:
	$(BUILD_SCRIPT) flatpak "$(VERSION)"

install-flatpak: flatpak
	flatpak install --user --reinstall "dist/dev-cleaner-$(VERSION)-x86_64.flatpak"

clean:
	rm -rf dist .flatpak-builder .tools
	$(CARGO) clean
