// wasm-pack regenerates pkg/package.json on every build.
import {readFileSync, writeFileSync} from 'node:fs'
const path = 'pkg/package.json'
const pkg = JSON.parse(readFileSync(path))
pkg.type = 'module'
writeFileSync(path, JSON.stringify(pkg, null, 2) + '\n')
