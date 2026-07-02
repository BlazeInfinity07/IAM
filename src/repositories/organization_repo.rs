use sqlx::{PgPool, Error};
use uuid::Uuid;
use crate::models::organizations::Organization;

pub async fn create_organization(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    slug: &str,
) -> Result<Organization, Error> {
    let mut tx = pool.begin().await?;

    let org = sqlx::query_as!(
        Organization,
        r#"
        INSERT INTO organizations (id, name, slug)
        VALUES ($1, $2, $3)
        RETURNING id, name, slug, created_at as "created_at!"
        "#,
        Uuid::new_v4(),
        name,
        slug
    )
    .fetch_one(&mut *tx)
    .await?;

    let owner_role_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO roles (id, organization_id, name)
        VALUES ($1, $2, $3)
        "#,
        owner_role_id,
        org.id,
        "Owner"
    )
    .execute(&mut *tx)
    .await?;

    let membership_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO memberships (id, user_id, organization_id)
        VALUES ($1, $2, $3)
        "#,
        membership_id,
        user_id,
        org.id
    )
    .execute(&mut *tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO member_roles (membership_id, role_id)
        VALUES ($1, $2)
        "#,
        membership_id,
        owner_role_id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(org)
}

/// Fetch a single organization by its UUID
pub async fn get_organization_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Organization, Error> {
    sqlx::query_as!(
        Organization,
        r#"
        SELECT id, name, slug, created_at as "created_at!"
        FROM organizations
        WHERE id = $1
        "#,
        id
    )
    .fetch_one(pool)
    .await
}

/// Fetch all organizations a user is a member of (paginated)
pub async fn list_organizations_for_user(
    pool: &PgPool,
    user_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Organization>, Error> {
    sqlx::query_as!(
        Organization,
        r#"
        SELECT o.id, o.name, o.slug, o.created_at as "created_at!"
        FROM organizations o
        INNER JOIN memberships m ON o.id = m.organization_id
        WHERE m.user_id = $1
        ORDER BY o.created_at DESC
        LIMIT $2 OFFSET $3
        "#,
        user_id,
        limit,
        offset
    )
    .fetch_all(pool)
    .await
}