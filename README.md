# apple-photos-export

![Rust](https://img.shields.io/badge/Rust-d6a672?style=for-the-badge&logo=rust)

This utility program exports all images and videos from an Apple Photos Library to a local directory for backup
purposes. The library is accessed read-only and is never modified in any way.

> [!IMPORTANT]
> The project works by reverse-engineering the Apple Photos Library database and file structure. Thus, it is not
> guaranteed to work with future versions of the Photos app, or at all. Use it at your own risk and always keep a backup
> of your library.

## Highlights

Features of this program include (but are not limited to):

- List all albums of the library
- Export all images and videos from the Photos Library to a local directory
- Different export album structures are supported, e.g.:
    - Flat (default)
    - By album
    - By year/month
    - By year/month/album
- Restore original filenames used when importing the assets into the library
- Sync mode:
    - Skip assets that already have been exported
    - Delete existing assets that are no longer part of the library
- Handle JPEG/RAW pairs
- Dry-run mode to test the export without actually copying any files

## Compatibility

> [!NOTE]
> This program is intended to work on macOS Sequoia and above.

Compatibility has briefly been tested on the following versions of macOS:

| Generation | Version | Compatibility |
|------------|---------|---------------|
| Golden Gate      | 27.2    | ✅            |
| Tahoe      | 26.6    | ✅            |
| Tahoe      | 26.5    | ❓            |
| Tahoe      | 26.4    | ✅            |
| Tahoe      | 26.3    | ✅            |
| Tahoe      | 26.2    | ✅            |
| Tahoe      | 26.1    | ❓            |
| Tahoe      | 26.0    | ✅            | 
| Sequoia    | 15.6    | ✅            |
| Sequoia    | 15.5    | ❓            |
| Sequoia    | 15.4    | ❓            |
| Sequoia    | 15.3    | ❓            |
| Sequoia    | 15.2    | ❓            |
| Sequoia    | 15.1    | ❓            |
| Sequoia    | 15.0    | ❓            |
| Sonoma     | 14.6    | ❌            |
| Sonoma     | 14.5    | ❌            |
| Sonoma     | 14.4    | ❌            |
| Sonoma     | 14.3    | ❌            |
| Sonoma     | 14.2    | ❌            |
| Sonoma     | 14.1    | ❌            |
| Sonoma     | 14.0    | ❌            |

Legend: Compatible (✅), Not yet tested (❓), Incompatible (❌)

## Changelog

For an overview of the changes made between each version, please have a look at the releases page.

## Installation

Builds of this app are automatically published on release. You can find the binaries attached to the respective
GitHub release.

On macOS, the preferred way of installing this app is via Homebrew:

```shell
$ brew install haukesomm/repo/apple-photos-export
```

> [!IMPORTANT]
> Releases of this app are _not signed_.  
> macOS will complain about this and refuse to execute the app until you painstakingly white-list it via the system
> settings.

> [!IMPORTANT]
> Currently, binaries of this app are only provided for __macOS on ARM__, i.e. M-series Macs.  
> Attempting to install the Homebrew formula on other platforms will result in an unspecific error.
>
> Users on other OSs/architectures should still be able to build the app locally on most other Unix-like operating
> systems, though.

Of course, the latest commit can always be built locally as well, with no special magic required:

```shell
cargo build
```

## Usage

> [!CAUTION]
> Remember to test the different configuration options using the `-d` flag (dry-run) before running any actual exports!

### Listing albums

```shell
$ apple-photos-export <LIBRARY_PATH> list-albums
```

### Exporting assets

```shell
$ apple-photos-export <LIBRARY_PATH> export [OPTIONS] <OUTPUT_DIR>
```

Use `apple-photos-export export --help` for a list of available configuration options.

#### Examples

The following snippets show as an example how to export assets from a Photos Library and may be used as a starting
point.

  <details>
    <summary>Example usage snippets</summary>

##### Full export structured by year/month/album

- Exports everything, including hidden assets
    - Restores the original filenames used when importing the assets to the library
    - Groups the assets in a `Year/Month/Album` structure
    - Includes both the original and edited versions of each asset
    - Flattens the album structure

  ```shell
  $ apple-photos-export <LIBRARY_PATH> export <OUTPUT_DIR> -Mrfe
  ```

##### Only include assets that are part of one or more albums

- Exports all assets that _are_ part of the given albums (in this case `700` and `701`)
    - Album IDs can be obtained via the `list-albums` command

  ```shell
  $ apple-photos-export <LIBRARY_PATH> export <OUTPUT_DIR> -a=700,701
  ```

##### Exclude assets that are part of at least one given album

- Exports all assets that _are not_ part of any of the given albums (in this case `700` and `701`)
    - Album IDs can be obtained via the `list-albums` command

  ```shell
  $ apple-photos-export <LIBRARY_PATH> export <OUTPUT_DIR> -A=700,701
  ```

  </details>

## Contributing

Contributions to this project are always welcome! 🎉

When opening a PR, please consider the following requirements:

1) This project uses conventional commit messages. If you open a PR, make sure your commits are structured accordingly.
