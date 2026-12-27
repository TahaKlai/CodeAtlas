# Running CodeAtlas

Extract the entire archive to a writable folder. Keep bin, frontend and examples together. The bundle contains the program, web assets and synthetic examples. No Node.js, JDK or Rust installation is needed.

## Windows x64

Double-click CodeAtlas.cmd. The launcher checks the loopback server and opens http://127.0.0.1:50900 in your default browser. Use Workspace → Open local folder to approve a Java or TypeScript project. Double-click Stop CodeAtlas.cmd to end this instance.

## Linux x64

From the extracted folder run `./bin/codeatlas serve examples/Orbit` and visit http://127.0.0.1:50900. To make a local project available in Workspace append `--approve /absolute/path/to/project`. Stop with Ctrl+C. Built and tested on the Ubuntu runner. Other distributions may require a compatible glibc.

## Review scope

Use only stable, authorized local directories. Processed reports may contain type names, API paths and filenames. Keep exports private. The server trusts local processes on this computer. Do not expose it via a proxy.

Java and TypeScript support is syntax-based. Dashed wildcard or HTTP edges indicate inferred references. Change impact identifies candidates for review. Simulations only remove one graph edge at a time. Git Evolution supports ordinary top-level .git directories. See the [project documentation](https://github.com/TahaKlai/CodeAtlas) for limits and metrics.
