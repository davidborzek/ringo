# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.15.0](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.14.4...ringo-flow-v0.15.0) - 2026-12-31

### Bug Fixes

- *(deps)* update rust crate rquickjs to 0.15 ([#168](https://github.com/davidborzek/ringo/pull/168))
- *(deps)* update rust crate croner to v5 ([#165](https://github.com/davidborzek/ringo/pull/165))

### Features

- *(ringo-flow)* run TypeScript scenarios directly ([#185](https://github.com/davidborzek/ringo/pull/185))
- *(ringo-flow)* [**breaking**] remove the deprecated Rhai frontend ([#183](https://github.com/davidborzek/ringo/pull/183))
- support cargo binstall and align install docs ([#137](https://github.com/davidborzek/ringo/pull/137))

## [0.14.4](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.14.3...ringo-flow-v0.14.4) - 2026-10-15

### Bug Fixes

- *(deps)* update rust crate rquickjs to 0.14 ([#124](https://github.com/davidborzek/ringo/pull/124))

## [0.14.3](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.14.2...ringo-flow-v0.14.3) - 2026-09-13

### Bug Fixes

- *(deps)* update rust dependencies (non-major) ([#120](https://github.com/davidborzek/ringo/pull/120))
- *(deps)* update rust crate croner to v4 ([#114](https://github.com/davidborzek/ringo/pull/114))

## [0.14.1](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.14.0...ringo-flow-v0.14.1) - 2026-08-24

### Documentation

- *(ringo-flow)* port the examples to JS and drop the Rhai ones ([#94](https://github.com/davidborzek/ringo/pull/94))

## [0.14.0](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.13.0...ringo-flow-v0.14.0) - 2026-08-07

### Bug Fixes

- *(ringo-flow)* refcount assert silencing across overlapping until()

### Documentation

- *(ringo-flow)* make JS the primary frontend, deprecate Rhai

### Features

- *(ringo-flow)* parametrised scenarios via scenario.each

## [0.13.0](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.12.2...ringo-flow-v0.13.0) - 2026-07-31

### Features

- *(ringo-flow)* QuickJS (JS/TS) scenario frontend ([#73](https://github.com/davidborzek/ringo/pull/73))

## [0.12.0](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.11.1...ringo-flow-v0.12.0) - 2026-07-17

### Bug Fixes

- *(ringo-flow)* check uses the same expr-depth limits as run
- *(ringo-flow)* resolve imports relative to the importing file

### Features

- *(ringo-flow)* let agents carry free-form metadata

## [0.11.1](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.11.0...ringo-flow-v0.11.1) - 2026-06-30

### Bug Fixes

- *(docker)* aarch64 outline-atomics link + Docker build CI gate ([#41](https://github.com/davidborzek/ringo/pull/41))

### Features

- live audio streaming in and out of a call ([#51](https://github.com/davidborzek/ringo/pull/51))
- *(ringo-flow)* allow multi-value SIP headers on the INVITE ([#50](https://github.com/davidborzek/ringo/pull/50))
- *(ringo-flow)* run every agent in its own process ([#48](https://github.com/davidborzek/ringo/pull/48))
- *(ringo-flow)* add `serve` monitor mode ([#47](https://github.com/davidborzek/ringo/pull/47))
- *(ringo-flow)* add --metrics for per-agent media quality ([#46](https://github.com/davidborzek/ringo/pull/46))
- *(ringo-flow)* assert on received DTMF ([#45](https://github.com/davidborzek/ringo/pull/45))
- *(ringo-flow)* RTP media stats + MOS assertions ([#43](https://github.com/davidborzek/ringo/pull/43))

## [0.11.0](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.10.1...ringo-flow-v0.11.0) - 2026-06-27

### Documentation

- polish ringo-flow API reference, add Homebrew, llms.txt & .d.rhai ([#32](https://github.com/davidborzek/ringo/pull/32))
- GitHub Pages site (ringo-phone + ringo-flow) ([#31](https://github.com/davidborzek/ringo/pull/31))

### Features

- call deflection via SIP 302 ([#34](https://github.com/davidborzek/ringo/pull/34))
- replace process-based baresip backend with FFI backend ([#33](https://github.com/davidborzek/ringo/pull/33))

## [0.10.1](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.10.0...ringo-flow-v0.10.1) - 2026-06-24

### Documentation

- add crates.io badges for ringo-flow ([#22](https://github.com/davidborzek/ringo/pull/22))

### Features

- *(ringo-flow)* scenario tags, skip and only ([#27](https://github.com/davidborzek/ringo/pull/27))
- *(ringo-flow)* HTTP mock server for webhook scenarios ([#26](https://github.com/davidborzek/ringo/pull/26))

## [0.10.0](https://github.com/davidborzek/ringo/compare/ringo-flow-v0.9.0...ringo-flow-v0.10.0) - 2026-06-22

### Features

- *(ringo-flow)* telephony scenario test runner on baresip ([#18](https://github.com/davidborzek/ringo/pull/18))
