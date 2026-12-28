//! Import of past years of contribution room.

use crate::{ApiResult, ImportQuery, ImportResult, bad, import};
use axum::Json;
use axum::http::StatusCode;
use engine::room::{Pool, RoomYear};
use serde::Serialize;
use storage::Store;
use utoipa::ToSchema;

/// What a room import holds.
#[derive(Serialize, ToSchema)]
pub(crate) struct RoomImport {
    /// The years to add, in file order.
    years: Vec<RoomYear>,
    /// Things to look at; they don't stop the import.
    notes: Vec<String>,
}

/// Imports a file in the room layout, or previews it.
pub(crate) fn import_room(store: &mut Store, text: &str, q: ImportQuery) -> ApiResult<(StatusCode, Json<ImportResult>)> {
    let parsed = import::room(text).map_err(bad)?;
    let today = chrono::Local::now().date_naive();
    let report = engine::room::room(&store.accounts()?, &store.check_ins()?, &store.room_starts()?, &store.room_years()?, &store.profile()?, today);
    let (mut years, mut notes, mut left_out) = (vec![], vec![], vec![]);
    for (row, y, unused) in parsed {
        let name = y.pool.as_str().to_uppercase();
        let statement = match y.pool {
            Pool::Tfsa => &report.tfsa,
            Pool::Rrsp => &report.rrsp,
            Pool::Fhsa => &report.fhsa,
        };
        let Some(s) = statement else {
            return Err(bad(format!("Row {row}: enter your {name} starting room on the Contribution room screen first.")));
        };
        if y.year >= s.start.year || s.years.iter().any(|x| x.year == y.year) {
            left_out.push(format!("{name} {}", y.year));
            continue;
        }
        if unused.is_some_and(|u| u != y.room - y.contributions) {
            notes.push(format!("Row {row}: {name} {}’s unused room isn’t its total room less contributions. Snowbank uses the difference.", y.year));
        }
        years.push(y);
    }
    if years.is_empty() {
        return Err(bad("The file has no years that Snowbank doesn't have already."));
    }
    if !left_out.is_empty() {
        notes.push(format!("Left out, as Snowbank has them already or works them out: {}.", left_out.join(", ")));
    }
    let mut res = ImportResult {
        saved: false,
        id: None,
        check_ins: 0,
        balances: 0,
        movements: 0,
        from: None,
        to: None,
        flags: vec![],
        expenses: None,
        pay: None,
        room: None,
    };
    let status = if q.preview {
        StatusCode::OK
    } else {
        res.id = Some(store.add_room_import(&q.name.unwrap_or_else(|| "room.csv".into()), &years)?);
        res.saved = true;
        StatusCode::CREATED
    };
    res.room = Some(RoomImport { years, notes });
    Ok((status, Json(res)))
}
