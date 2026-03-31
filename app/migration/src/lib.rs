pub use sea_orm_migration::prelude::*;

mod m20260130_173216_create_files_table;
mod m20260208_230256_create_stats_tables;
mod m20260212_231003_files_table_upgrade;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260130_173216_create_files_table::Migration),
            Box::new(m20260208_230256_create_stats_tables::Migration),
            Box::new(m20260212_231003_files_table_upgrade::Migration),
        ]
    }
}
