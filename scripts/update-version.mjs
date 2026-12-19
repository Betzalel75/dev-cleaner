import fs from "node:fs";

const version = process.argv[2];
if (!version) {
  throw new Error("Version manquante");
}

const cargoToml = fs.readFileSync("Cargo.toml", "utf8");
fs.writeFileSync(
  "Cargo.toml",
  cargoToml.replace(/^version = "[^"]+"/m, `version = "${version}"`),
);

const cargoLock = fs.readFileSync("Cargo.lock", "utf8");
fs.writeFileSync(
  "Cargo.lock",
  cargoLock.replace(
    /(\[\[package\]\]\nname = "dev-cleaner"\nversion = ")[^"]+(")/,
    `$1${version}$2`,
  ),
);

const packageJson = JSON.parse(fs.readFileSync("package.json", "utf8"));
packageJson.version = version;
fs.writeFileSync("package.json", `${JSON.stringify(packageJson, null, 2)}\n`);

const packageLock = JSON.parse(fs.readFileSync("package-lock.json", "utf8"));
packageLock.version = version;
if (packageLock.packages?.[""]) {
  packageLock.packages[""].version = version;
}
fs.writeFileSync("package-lock.json", `${JSON.stringify(packageLock, null, 2)}\n`);
