//! The stdio transport: one JSON-RPC message per line, on a reader and a writer.

use std::collections::HashMap;
use std::io::{ self, BufRead, Write };
use std::sync::{ Mutex, MutexGuard, PoisonError };
use serde_json::Value;
use unilang::interpreter::CancellationToken;
use crate::jsonrpc::parse_error;
use crate::server::{ CallInfo, McpServer, Step };

impl McpServer
{
  /// Serves MCP on this process's stdin and stdout until stdin closes — how an MCP client
  /// runs a local server. Nothing else may write to stdout meanwhile; logs go to stderr.
  ///
  /// # Errors
  ///
  /// As `serve`.
  pub fn serve_stdio( &self ) -> io::Result< () >
  {
    self.serve( io::stdin().lock(), io::stdout() )
  }

  /// Serves MCP over a line reader and a writer, one JSON-RPC message per line each way,
  /// until `input` ends.
  ///
  /// Each `tools/call` runs on its own thread, so pings and cancellations get through while
  /// it runs. `notifications/cancelled` cancels the call's context, and its reply is dropped,
  /// as MCP asks. Once `input` ends, calls still running finish and reply before this
  /// returns. A line that isn't JSON gets a parse error; a blank line is skipped.
  ///
  /// # Errors
  ///
  /// Reading `input` fails, or writing to `output` does. A write failing on a call's thread
  /// is dropped: by then the client is gone.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::registry::CommandRegistry;
  /// use unilang_mcp::McpServer;
  ///
  /// let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
  /// let mut output = Vec::new();
  /// McpServer::new( CommandRegistry::new() ).serve( input.as_bytes(), &mut output ).unwrap();
  /// assert_eq!( String::from_utf8( output ).unwrap(), "{\"id\":1,\"jsonrpc\":\"2.0\",\"result\":{}}\n" );
  /// ```
  pub fn serve< R : BufRead, W : Write + Send >( &self, input : R, output : W ) -> io::Result< () >
  {
    let output = Mutex::new( output );
    // Calls running now, by the JSON text of their request id: cancelling removes the entry,
    // which also tells the call not to reply.
    let running : Mutex< HashMap< String, CancellationToken > > = Mutex::new( HashMap::new() );
    std::thread::scope( | scope |
    {
      for line in input.lines()
      {
        let line = line?;
        if line.trim().is_empty()
        {
          continue;
        }
        let message : Value = match serde_json::from_str( &line )
        {
          Ok( message ) => message,
          Err( error ) =>
          {
            write_line( &output, &parse_error( &error ) )?;
            continue;
          },
        };
        match self.step( &message )
        {
          Step::Reply( Some( reply ) ) => write_line( &output, &reply )?,
          Step::Reply( None ) => {},
          Step::Cancel( request ) =>
          {
            if let Some( token ) = lock( &running ).remove( &request.to_string() )
            {
              token.cancel();
            }
          },
          Step::Call( call ) =>
          {
            let token = CancellationToken::new();
            let key = call.id.to_string();
            lock( &running ).insert( key.clone(), token.clone() );
            let ( output, running ) = ( &output, &running );
            scope.spawn( move ||
            {
              let context = self.context( &CallInfo::new( &call.command, &call.arguments ) ).with_cancellation( token );
              let reply = self.run( &call, context );
              if lock( running ).remove( &key ).is_some()
              {
                let _ = write_line( output, &reply );
              }
            });
          },
        }
      }
      Ok( () )
    })
  }
}

fn write_line< W : Write >( output : &Mutex< W >, message : &Value ) -> io::Result< () >
{
  let mut output = lock( output );
  writeln!( output, "{message}" )?;
  output.flush()
}

/// A poisoned lock still guards sound data here: every critical section is a single insert,
/// remove or write.
fn lock< T >( mutex : &Mutex< T > ) -> MutexGuard< '_, T >
{
  mutex.lock().unwrap_or_else( PoisonError::into_inner )
}
