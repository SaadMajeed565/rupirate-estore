// Framework personal access tokens table (Laravel Rust 0.7). The
// previous migration renamed the incompatible rupirate-sanctum
// table out of the way; every token must be reissued against this
// table, old tokens cannot migrate.
laravel::auth::tokens_table!();
