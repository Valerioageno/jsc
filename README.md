# JSC - Typescript/Javascript AOT Compiler

![CI workflow](https://github.com/Valerioageno/jsc/actions/workflows/CI.yml/badge.svg)

- [[#Overview|Overview]]
- [[#A Low Level JS Compiler is an Enabler|A Low Level JS Compiler is an Enabler]]
- [[#Architecture|Architecture]]
- [[#Dev Environment|Dev Environment]]
- [[#Similar Projects|Similar Projects]]

## Overview

JSC is an experimental TypeScript/JavaScript compiler.

It compiles the source code into LLVM IR and then the compiled output is linked using LLD.
The compiler includes its own operating system interfaces (only UNIX for now), allocator and garbage collector.

So far, only a tiny part of JavaScript is implemented and no optimizations are available - a custom runner of the 
official ECMAScript [test262](https://github.com/tc39/test262) suite is implemented to keep track of the progress.

At the current state, only a limited subset of the ECMAScript specification is implemented and the compiler 
is only testable in the docker environment available in the [Dev environment](#Dev-environment) at the command: `jsc`.

The current focus is to build the right architecture/system on top of which building the compiler.

## A Low Level JS Compiler is an Enabler

A JavaScript compiler would unlock a ton of capabilities across a number of domains that currently aren't available 
for JS (or they are very inefficient).

Following some examples:

- Any kind of UI can be written natively using any JS framework (desktop, mobile app, vehicle cockpits, home appliances, etc)
- Native games can be developed using Three.js / Babylon.js / etc
- JS apps can access real low level multi-threading
- Free performance gain, lower memory footprint and more efficient disk usage

## Architecture

Checkout the [[ARCHITECTURE|ARCHITECTURE.md]] file for more.

## Dev Environment

The environment is based on Docker and Docker Compose. To set up the development environment, run the following commands:

```sh
docker compose -f docker/compose.yml up --build -d

docker exec -it jsc-source-container /bin/bash
```

The main scripts are aliased in the container and are available by just running `run`, `build` or `clean`. This way we can test real javascript files in the `/tmp` directory by building the project and just call `jsc` from there.

## Similar Projects
- [CanadaHonk/porffor](https://github.com/CanadaHonk/porffor)
- [vercel-labs/scriptc](https://github.com/vercel-labs/scriptc)
