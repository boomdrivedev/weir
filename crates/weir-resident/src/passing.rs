//! A tool's events registered in its store's schema so that one whose
//! arguments its type does not read shuts no store
//! (no-event-stops-a-stores-tables). LiveStore reads an event's arguments as
//! the event's type before it calls the materializer, and shuts the store
//! where a field is missing or of another type. [`materialize!`] registers
//! the event over arguments of any form, under its own name and with its own
//! schema, and so with the schema's hash that LiveStore keeps beside each
//! event. It reads the arguments as the type itself, and an event that does
//! not read writes no row. The event stays in the log, and the store names it
//! ([`OpenStore::not_taken`]).
//!
//! [`materialize!`]: crate::materialize!
//! [`OpenStore::not_taken`]: crate::store::OpenStore::not_taken

use livestore_schema::value_schema;

#[doc(hidden)]
pub use livestore_schema::{
    Event, EventDef, IntoStatements, MaterializeContext, MaterializeError, SchemaBuilder,
    SqlStatement,
};
#[doc(hidden)]
pub use serde::{Deserialize, Deserializer, Serialize, Serializer};
#[doc(hidden)]
pub use serde_json::Value;

/// `$builder`, LiveStore's builder of a store's schema, with the event
/// `$event` and its materializer, as `$builder.materialize::<$event, _>(..)`
/// gives it, but for an event whose arguments the type `$event` does not
/// read: it writes no row, and the store goes on with the next event
/// (no-event-stops-a-stores-tables). A materializer that fails on an event
/// that its type reads still shuts the store, so a tool judges the event in
/// it and gives no statement for one that cannot stand.
///
/// A tool registers each event that its store pulls by this macro. `$event`
/// is a type by its path, and none that a function takes as a parameter.
///
/// ```
/// use livestore_schema::{Column, Event, MaterializeError, Schema, SqlStatement, SqlValue, Table};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Event, Serialize, Deserialize)]
/// #[event(name = "v1.NoteWritten")]
/// struct NoteWritten {
///     id: String,
/// }
///
/// let notes = Table::new("notes").column(Column::text("id").primary_key());
/// let schema = Schema::builder().table(notes);
/// let schema = weir_resident::materialize!(schema, NoteWritten, |note, _| {
///     Ok::<_, MaterializeError>(SqlStatement::new(
///         r#"insert into "notes" ("id") values (?)"#,
///         vec![SqlValue::Text(note.id)],
///     ))
/// });
/// assert!(schema.build().event("v1.NoteWritten").is_some());
/// ```
#[macro_export]
macro_rules! materialize {
    ($builder:expr, $event:ty, $materialize:expr $(,)?) => {{
        let builder: $crate::passing::SchemaBuilder = $builder;
        let materialize = $crate::passing::passing::<$event, _, _>($materialize);
        {
            /// The event's arguments as the log holds them.
            struct AsHeld($crate::passing::Value);

            impl $crate::passing::Serialize for AsHeld {
                fn serialize<S: $crate::passing::Serializer>(
                    &self,
                    serializer: S,
                ) -> ::std::result::Result<S::Ok, S::Error> {
                    $crate::passing::Serialize::serialize(&self.0, serializer)
                }
            }

            impl<'de> $crate::passing::Deserialize<'de> for AsHeld {
                fn deserialize<D: $crate::passing::Deserializer<'de>>(
                    deserializer: D,
                ) -> ::std::result::Result<Self, D::Error> {
                    <$crate::passing::Value as $crate::passing::Deserialize>::deserialize(
                        deserializer,
                    )
                    .map(AsHeld)
                }
            }

            impl $crate::passing::Event for AsHeld {
                const NAME: &'static str = <$event as $crate::passing::Event>::NAME;

                fn def() -> &'static $crate::passing::EventDef<Self> {
                    static DEF: ::std::sync::LazyLock<$crate::passing::EventDef<AsHeld>> =
                        ::std::sync::LazyLock::new($crate::passing::as_held::<$event, AsHeld>);
                    &DEF
                }
            }

            builder.materialize::<AsHeld, _>(move |held, context| materialize(&held.0, context))
        }
    }};
}

/// The definition of the event `E`, its name, its schema and so the schema's
/// hash, over the arguments `A`.
#[doc(hidden)]
pub fn as_held<E: Event, A: Serialize + serde::de::DeserializeOwned>() -> EventDef<A> {
    let of = E::def();
    EventDef::__derive(
        E::NAME,
        of.client_only,
        of.schema.clone().unwrap_or_else(value_schema::any),
        None,
        &[],
    )
}

/// `materialize` over the arguments of `E` as the log holds them: no
/// statement where `E`'s own definition does not read them.
#[doc(hidden)]
pub fn passing<E, R, F>(
    materialize: F,
) -> impl Fn(&Value, &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError>
       + Send
       + Sync
       + 'static
where
    E: Event,
    R: IntoStatements,
    F: Fn(E, &MaterializeContext<'_>) -> Result<R, MaterializeError> + Send + Sync + 'static,
{
    move |args: &Value, context: &MaterializeContext<'_>| match E::def().decode(args) {
        Ok(event) => materialize(event, context).map(IntoStatements::into_statements),
        Err(_) => Ok(Vec::new()),
    }
}
