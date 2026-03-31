use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // stats events table
        manager
            .create_table(
                Table::create()
                    .table(StatEvents::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(StatEvents::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .extra("DEFAULT gen_random_uuid()".to_string()),
                    )
                    .col(
                        ColumnDef::new(StatEvents::EventType)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(StatEvents::Timestamp)
                            .timestamp_with_time_zone()
                            .not_null()
                            .extra("DEFAULT NOW()".to_string()),
                    )
                    .col(ColumnDef::new(StatEvents::ValueChanged).big_integer())
                    .to_owned(),
            )
            .await?;
        // aggregated stats in a single row table
        manager
            .create_table(
                Table::create()
                    .table(AggregateStats::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(AggregateStats::Id)
                            .integer()
                            .not_null()
                            .primary_key()
                            .extra("DEFAULT 1".to_string()),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::TotalDirectories)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::TotalFilesUploaded)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::TotalStorageUsed)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::TotalUsers)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::TotalViews)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::UsersRegistered)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(AggregateStats::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .extra("DEFAULT NOW()".to_string()),
                    )
                    .to_owned(),
            )
            .await?;
        // initial row insertion for aggregated stats
        manager
            .exec_stmt(
                Query::insert()
                    .into_table(AggregateStats::Table)
                    .columns([
                        AggregateStats::Id,
                        AggregateStats::TotalDirectories,
                        AggregateStats::TotalFilesUploaded,
                        AggregateStats::TotalStorageUsed,
                        AggregateStats::TotalUsers,
                        AggregateStats::UsersRegistered,
                    ])
                    .values_panic([
                        1.into(),
                        0.into(),
                        0.into(),
                        0.into(),
                        0.into(),
                        0.into(),
                    ])
                    .on_conflict(
                        OnConflict::column(AggregateStats::Id)
                            .do_nothing()
                            .to_owned(),
                    )
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(StatEvents::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(AggregateStats::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(Iden)]
enum StatEvents {
    Table,
    Id,
    EventType,
    Timestamp,
    ValueChanged,
}

#[derive(Iden)]
enum AggregateStats {
    Table,
    Id,
    TotalDirectories,
    TotalFilesUploaded,
    TotalStorageUsed,
    TotalUsers,
    TotalViews,
    UsersRegistered,
    UpdatedAt,
}
