# words

A command that counts:
- letters (chars)
- words
- lines
- file size in bytes, Mib and MB

and also calculates:
- average bytes per char
- average bits per char

# How to use this:

You should have rustup installed, so you can run this:
```sh
cargo install --git https://github.com/no-development-group/words
```
now you can run ``words`` everywhere, like this:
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
*this ouput is from main.rs*

# Updating
This project will be maintained, updates will be rare but in the case of an update you can either:

Reinstall
```sh
cargo install --git https://github.com/no-development-group/words
```

> [!TIP]
> Useing ``cargo-update`` is recomended, it is easier, and can update more then just ``words``.

Alternativly if you have multiple installs form git repos you can install ``cargo-update``:
```sh
cargo install cargo-update
```

To update just ``words``
```sh
cargo install-update words
```
To update everything from git repos
```sh
cargo install-update -a
```