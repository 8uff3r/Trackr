use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create users table
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Users::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Users::Name).string().not_null())
                    .col(ColumnDef::new(Users::Email).string().not_null())
                    .col(
                        ColumnDef::new(Users::CreatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        // Create media table
        manager
            .create_table(
                Table::create()
                    .table(Media::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Media::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Media::Title).text().not_null())
                    .col(ColumnDef::new(Media::Description).text())
                    .col(ColumnDef::new(Media::ReleaseYear).integer())
                    .col(ColumnDef::new(Media::MediaType).string().not_null())
                    .col(ColumnDef::new(Media::PosterUrl).text())
                    .col(ColumnDef::new(Media::BackdropUrl).text())
                    .col(
                        ColumnDef::new(Media::CreatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Media::UpdatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        // Create tracking table
        manager
            .create_table(
                Table::create()
                    .table(Tracking::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Tracking::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Tracking::UserId).integer().not_null())
                    .col(ColumnDef::new(Tracking::MediaId).integer().not_null())
                    .col(ColumnDef::new(Tracking::Status).string().not_null())
                    .col(ColumnDef::new(Tracking::Rating).integer())
                    .col(ColumnDef::new(Tracking::Notes).text())
                    .col(ColumnDef::new(Tracking::Progress).integer())
                    .col(ColumnDef::new(Tracking::StartedAt).date_time())
                    .col(ColumnDef::new(Tracking::CompletedAt).date_time())
                    .col(
                        ColumnDef::new(Tracking::CreatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Tracking::UpdatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_tracking_user_id")
                            .from(Tracking::Table, Tracking::UserId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_tracking_media_id")
                            .from(Tracking::Table, Tracking::MediaId)
                            .to(Media::Table, Media::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Tracking::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Media::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Users::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    Name,
    Email,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Media {
    Table,
    Id,
    Title,
    Description,
    ReleaseYear,
    MediaType,
    PosterUrl,
    BackdropUrl,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Tracking {
    Table,
    Id,
    UserId,
    MediaId,
    Status,
    Rating,
    Notes,
    Progress,
    StartedAt,
    CompletedAt,
    CreatedAt,
    UpdatedAt,
}