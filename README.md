# currency-cldr

Proc macro that generates a `Currency` type from CLDR data at compile time.

```rust
currency_cldr::currencies!();

let rupiah = Currency::new("IDR").unwrap();
assert_eq!(rupiah.minor_units(), 0);
```

Update data (CLDR tag in `scripts/update_data.rs`):

```sh
./scripts/update_data.rs
```
