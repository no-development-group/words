# words

A command that counts:
- letters (chars)
- words
- lines
- file size in bytes, MiB, and MB

and also calculates:
- average bytes per char
- average bits per char

# How to use this:

You should have rustup installed, so you can run this:
```sh
cargo install --git https://github.com/no-development-group/words
```
Now you can run `words` everywhere, like this:
```sh
words MyMdFile.md 
```
and get an output like this:
```
File: src/main.rs
                Lines:  92
                Words:  244
           Characters:  2328
            File size:  2328 bytes
            File size:  0.0022 MiB (0.0023 MB)
       Avg bytes/char:  1.0000
        Avg bits/char:  8.0000
```
*this output is from main.rs*

# Updating
This project will be maintained. Updates will be rare, but in the case of an update you can either:

Reinstall
```sh
cargo install --git https://github.com/no-development-group/words
```

> [!TIP]
> Using `cargo-update` is recommended; it is easier and can update more than just `words`.

> [!CAUTION]
> ``cargo update`` currently has an issue ([#350](https://github.com/nabijaczleweli/cargo-update/issues/350)), so seeing something like this should be expected until it is fixed:
> ```
> Package  Installed                                 Latest                                                       Needs update
> words    9fb0863ad78bd94b6cc9e73f9bd4d42c98600370  git error: there is no TLS stream available; class=Ssl (16)  No
> ```

To update multiple crates from git repos, you can install `cargo-update`:
```sh
cargo install cargo-update
```

To update everything from git repos
```sh
cargo install-update --all --git
```