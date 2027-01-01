//! Serves a small note store as a REST API on `http://127.0.0.1:3000`.
//!
//! ```sh
//! cargo run -q -p unilang_http --example notes_api &
//! curl -s -X POST http://127.0.0.1:3000/note/add -H 'content-type: application/json' -d '{"text":"buy milk"}'   # 1
//! curl -s http://127.0.0.1:3000/note/list                                                                       # ["buy milk"]
//! curl -s -i http://127.0.0.1:3000/note/add                                                                     # 405, Allow: POST
//! curl -s -X POST http://127.0.0.1:3000/note/add -d '{}'                                                        # 422, the error envelope
//! curl -s -X DELETE http://127.0.0.1:3000/note/clear                                                            # 1
//! ```

use std::sync::{ Arc, Mutex, PoisonError };
use unilang::data::{ ArgumentDefinition, CommandDefinition, Effect, Kind, ValidationRule };
use unilang::registry::CommandRegistry;
use unilang_http::HttpApi;

fn main() -> std::io::Result< () >
{
  let router = HttpApi::new( registry() ).router();
  tokio::runtime::Runtime::new()?.block_on( async
  {
    let listener = tokio::net::TcpListener::bind( "127.0.0.1:3000" ).await?;
    eprintln!( "notes on http://127.0.0.1:3000" );
    axum::serve( listener, router ).await
  })
}

fn registry() -> CommandRegistry
{
  let notes = Arc::new( Mutex::new( Vec::< String >::new() ) );
  let mut registry = CommandRegistry::new();

  let add = CommandDefinition::former()
    .name( ".note.add" )
    .description( "Adds a note, answering how many there are" )
    .arguments( vec![ ArgumentDefinition::former().name( "text" ).kind( Kind::String ).validation_rules( vec![ ValidationRule::MinLength( 1 ) ] ).end() ] )
    .output_schema( Kind::Integer )
    .effect( Effect::Mutating )
    .end();
  let store = notes.clone();
  registry.register_typed( &add, move | command, _ |
  {
    let mut notes = store.lock().unwrap_or_else( PoisonError::into_inner );
    notes.push( command.get_string( "text" ).unwrap_or_default().to_string() );
    Ok( i64::try_from( notes.len() ).unwrap_or( i64::MAX ) )
  }).expect( "the definition is valid" );

  let list = CommandDefinition::former()
    .name( ".note.list" )
    .description( "Lists the notes" )
    .output_schema( Kind::List( Box::new( Kind::String ), None ) )
    .effect( Effect::ReadOnly )
    .end();
  let store = notes.clone();
  registry.register_typed( &list, move | _, _ | Ok( store.lock().unwrap_or_else( PoisonError::into_inner ).clone() ) ).expect( "the definition is valid" );

  let clear = CommandDefinition::former()
    .name( ".note.clear" )
    .description( "Deletes every note, answering how many there were" )
    .output_schema( Kind::Integer )
    .effect( Effect::Destructive )
    .http_method_hint( "DELETE" )
    .end();
  registry.register_typed( &clear, move | _, _ |
  {
    let removed = core::mem::take( &mut *notes.lock().unwrap_or_else( PoisonError::into_inner ) );
    Ok( i64::try_from( removed.len() ).unwrap_or( i64::MAX ) )
  }).expect( "the definition is valid" );

  registry
}
