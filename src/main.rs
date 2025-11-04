use clap::{Parser, Subcommand};
use ngram::client::Client;
use ngram::server::Server;

// TODO:
// Fill out the `Args` struct to parse the command line arguments. You may find clap "subcommands"
// helpful.
/// An archive service allowing publishing and searching of books
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Start the server
    Server {
        /// Port to listen on
        port: u16,
    },
    /// Client mode
    Client {
        /// Server address
        address: String,
        /// Server port
        port: u16,
        #[command(subcommand)]
        operation: ClientOperation,
    },
}

#[derive(Subcommand, Debug)]
enum ClientOperation {
    /// Publish a document
    Publish {
        /// Path to the document
        path: String,
    },
    /// Search for a word
    Search {
        /// Word to search for
        word: String,
    },
    /// Retrieve a document
    Retrieve {
        /// Document ID
        id: usize,
    },
}

// TODO:
// Inspect the contents of the `args` struct that has been created from the command line arguments
// the user passed. Depending on the arguments, either start a server or make a client and send the
// appropriate request. You may find it helpful to print the request response.
fn main() {
    let args = Args::parse();

    match args.command {
        Command::Server { port } => {
            let server = Server::new();
            println!("Starting server on port {}", port);
            server.run(port);
        }
        Command::Client {
            address,
            port,
            operation,
        } => {
            let client = Client::new(&address, port);
            match operation {
                ClientOperation::Publish { path } => match client.publish_from_path(&path) {
                    Some(response) => println!("{:?}", response),
                    None => println!("Failed to publish document"),
                },
                ClientOperation::Search { word } => match client.search(&word) {
                    Some(response) => println!("{:?}", response),
                    None => println!("Failed to search"),
                },
                ClientOperation::Retrieve { id } => match client.retrieve(id) {
                    Some(response) => println!("{:?}", response),
                    None => println!("Failed to retrieve document"),
                },
            }
        }
    }
}
