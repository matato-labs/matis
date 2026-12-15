use anyhow::Result;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, IntoActiveModel};

// The widest graph row has 11 columns: 90 rows use 990 of SQLite's conservative 999 binds.
const BATCH_ROWS: usize = 90;

pub(super) async fn insert<E: EntityTrait>(
    connection: &impl ConnectionTrait,
    mut rows: impl Iterator<Item = Result<E::Model>>,
) -> Result<()>
where
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    loop {
        let batch = rows
            .by_ref()
            .take(BATCH_ROWS)
            .map(|row| row.map(IntoActiveModel::into_active_model))
            .collect::<Result<Vec<_>>>()?;
        if batch.is_empty() {
            return Ok(());
        }
        let expected = batch.len() as u64;
        let affected = E::insert_many(batch).exec_without_returning(connection).await?;
        if affected != expected {
            return Err(DbErr::RecordNotInserted.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::models::*;
    use cucumber::{then, when};
    use sea_orm::Iterable;

    #[when("graph storage prepares full batches for every graph table")]
    fn full_batches(world: &mut crate::World) {
        let bindings = [
            graph_nodes::Column::iter().count(),
            graph_files::Column::iter().count(),
            graph_symbols::Column::iter().count(),
            graph_node_metrics::Column::iter().count(),
            graph_node_decorators::Column::iter().count(),
            graph_edges::Column::iter().count(),
            graph_diagnostics::Column::iter().count(),
            graph_mutation_candidates::Column::iter().count(),
        ]
        .map(|columns| BATCH_ROWS * columns);
        world.put(bindings);
    }

    #[then(expr = "each graph storage batch needs at most {int} SQLite bindings")]
    fn within_budget(world: &mut crate::World, limit: usize) {
        for count in world.get::<[usize; 8]>() {
            assert!(*count <= limit, "{count} bindings exceed {limit}");
        }
    }
}
