use rusqlite::{Connection, OptionalExtension, params};

use super::Store;
use super::codec::{encode_tag, millis};
use crate::error::StoreError;
use crate::handoff::HandoffPacket;
use crate::ids::SessionId;
use crate::session::Stage;

pub(super) fn insert(connection: &Connection, packet: &HandoffPacket) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO handoff_packets (id, session_id, from_stage, to_stage, attempt, body, \
         created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
         ON CONFLICT (id) DO UPDATE SET body = excluded.body, attempt = excluded.attempt",
        params![
            packet.id.to_string(),
            packet.session_id.to_string(),
            encode_tag(&packet.from_stage)?,
            encode_tag(&packet.to_stage)?,
            packet.attempt,
            serde_json::to_string(packet)?,
            millis(packet.created_at),
        ],
    )?;
    Ok(())
}

fn decode(bodies: Vec<String>) -> Result<Vec<HandoffPacket>, StoreError> {
    bodies
        .iter()
        .map(|body| Ok(serde_json::from_str(body)?))
        .collect()
}

impl Store {
    pub fn insert_handoff(&self, packet: &HandoffPacket) -> Result<(), StoreError> {
        insert(&*self.lock()?, packet)
    }

    pub fn handoffs(&self, session_id: SessionId) -> Result<Vec<HandoffPacket>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT body FROM handoff_packets WHERE session_id = ?1 ORDER BY created_at, id",
        )?;
        let bodies = statement
            .query_map(params![session_id.to_string()], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        decode(bodies)
    }

    pub fn latest_handoff(
        &self,
        session_id: SessionId,
        to_stage: Stage,
    ) -> Result<Option<HandoffPacket>, StoreError> {
        let connection = self.lock()?;
        let body = connection
            .query_row(
                "SELECT body FROM handoff_packets WHERE session_id = ?1 AND to_stage = ?2 \
                 ORDER BY created_at DESC, id DESC LIMIT 1",
                params![session_id.to_string(), encode_tag(&to_stage)?],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        body.map(|body| Ok(serde_json::from_str(&body)?))
            .transpose()
    }
}
