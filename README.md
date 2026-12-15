> [!WARNING]
> The library API may change any day of the week. The CLI should be stable enough, but there are no guarantees.

# rikaigloss

[![Build status](https://github.com/Ajatt-Tools/rikaigloss/workflows/ci/badge.svg)](https://github.com/Ajatt-Tools/rikaigloss/actions)
[![Crates.io](https://img.shields.io/crates/v/rikaigloss.svg)](https://crates.io/crates/rikaigloss)
[![Chat](https://img.shields.io/badge/chat-join-green.svg)](https://tatsumoto-ren.github.io/blog/join-our-community.html)
[![Patreon](https://img.shields.io/badge/donate-black?logo=monero)](https://ajatt.top/blog/donating-to-tatsumoto.html)

Tool for converting, from and to, different glossary (i.e. dictionary) formats.

Inspired by [pyglossary](https://github.com/ilius/pyglossary).

The name is a wordplay on pandoc and pyglossary, and the famous character of Voltaire's Candide.

It only targets a subset of the functionality that is relevant to [wiktionary-to-rikaitan](https://github.com/Ajatt-Tools/wiktionary-to-rikaitan). The objective is mainly to do a better job in that particular subset, and (maybe, if I ever learn how to add some bindings) to allow some glossary creation API in dotnet.

At the moment it supports Rikaitan, Stardict and Mdict, and reads ABBYY Lingvo DSL.

## Usage

To install, download the binary for your platform from the [releases page](https://github.com/Ajatt-Tools/rikaigloss/releases), or use cargo:

```console
$ cargo install rikaigloss
```

Then run (the format is detected from the extension, f.e. .ifo for Stardict):

```console
$ rikaigloss path/to/stardict.ifo path/to/out.zip
```

The input can also be a folder or archive (zip, 7z) holding the dictionary, detected from what it holds. To convert every dictionary under a folder, mirroring it in the output folder:

```console
$ rikaigloss path/to/folder path/to/out --batch --wformat rikaitan
```

Use `rikaigloss --help` to show the help menu.

## Readers

Every non-trivial format targets a concrete reader, f.e. [goldendict-ng] in the case of Mdict. While other readers may be able to import the format, they usually don't support the same range of features. Here is the list of targets:

| Format | Target Reader |
|--------|--------------|
| Rikaitan | [rikaitan] |
| Stardict | [koreader] |
| Mdict | [goldendict-ng] |
| DSL (read only) | [goldendict-ng] |

[rikaitan]: https://github.com/Ajatt-Tools/rikaitan
[koreader]: https://github.com/koreader/koreader
[goldendict-ng]: https://github.com/xiaoyifang/goldendict-ng

## Library

You can use this as a library to make dictionaries, but that is not a priority.

There is no lookup API and there won't be one: we only do conversions.

## TODO
- [ ] Make a good stardict from jmdict-rikaitan!!
  - [ ] Star icon
  - [ ] Requires glossary transform
  - [ ] Compact mode (?)
    - [ ] Can we pass an extra data_file via CLI?
