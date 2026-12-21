use serde::Serialize;
use time::PrimitiveDateTime;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct VentaResumen {
    pub id: Uuid,
    pub created_at: Option<PrimitiveDateTime>,
    pub estado: String,
    pub sucursal: String,
    pub cliente: String,
    pub total: f64,
    pub id_cliente: Uuid,
    pub id_sucursal: Uuid,
}
