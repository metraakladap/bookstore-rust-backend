use super::m20220101_000001_create_user_table;
use sea_orm_migration::{prelude::*, schema::*};
use crate::migrator::m20220101_000001_create_user_table::User;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Author::Table)
                    .if_not_exists()
                    .col(
                        pk_auto(Author::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(string(Author::UserId).integer().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-author-user-id")
                            .from(Author::Table, Author::UserId)
                            .to(User::Table, User::Id)
                    )
                    .col(string(Author::Firstname).string().not_null())
                    .col(string(Author::Lastname).string().not_null())
                    .col(string(Author::Bio).string().not_null())
                    .col(
                        string(Author::CreatedAt)
                            .timestamp()
                            .extra("DEFAULT CURRENT_TIMESTAMP".to_owned()),
                    )
                    .col(
                        string(Author::UpdatedAt)
                            .timestamp()
                            .extra("DEFAULT CURRENT_TIMESTAMP".to_owned()),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Author::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Author {
    Table,
    Id,
    UserId,
    Firstname,
    Lastname,
    Bio,
    CreatedAt,
    UpdatedAt,
}
