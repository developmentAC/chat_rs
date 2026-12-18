// Import necessary modules for command-line arguments, networking, threading, and input/output
use colored::Colorize;
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::thread;

mod toml_extract; // Extract and print the version information according to the toml file

// Print colored text to the console
fn colour_print(text: &str, colour: &str) {
    match colour {
        "flush_green" => {
            print!("\x1b[2K\r"); // Clear the line and move to the beginning
            io::stdout().flush().unwrap();
            print!(" {}", text.bright_green().bold());
            io::stdout().flush().unwrap();
        }
        "green" => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_green().bold());
        }
        "green_noLineFeed" => {
            print!("\x1b[2K\r");
            print!("{}", text.bright_green().bold());
        }
        "red" => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_red().bold());
        }
        "cyan" => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_cyan().bold());
        }
        "purple" => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_purple().bold());
        }
        "purple_noLineFeed" => {
            print!("\x1b[2K\r");
            print!("{}", text.bright_purple().bold());
        }
        "blue" => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_blue().bold());
        }
        "yellow" => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_yellow().bold());
        }
        "yellow_noLineFeed" => {
            print!("\x1b[2K\r");
            print!("{}", text.bright_yellow().bold());
        }
        _ => {
            print!("\x1b[2K\r");
            println!("{}", text.bright_yellow().bold());
        }
    }
}

// Function to determine the local IP address of the machine
// This is useful for users to identify their IP address when setting up the server
fn get_local_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?; // Bind to an available port
    socket.connect("8.8.8.8:80").ok()?; // Connect to a public DNS server to determine the local IP address
    socket.local_addr().ok().map(|addr| addr.ip()) // Extract and return the local IP address
}

// Function to handle communication with a connected client
// This function runs in a separate thread for each client
fn handle_client(stream: TcpStream) {
    let peer = match stream.peer_addr() {
        Ok(peer) => peer,
        Err(e) => {
            eprintln!("Failed to get client address: {}", e);
            return;
        }
    };
    for line in BufReader::new(stream).lines() {
        match line {
            Ok(message) => {
                let msg = format!("\t Received from {peer}: {message}");
                colour_print(&msg, "yellow");
            }
            Err(e) => {
                eprintln!("Failed to read from socket: {}", e); // Handle read errors
                break;
            }
        }
    }
}

fn read_username(reader: &mut impl BufRead, output: &mut impl Write) -> io::Result<Option<String>> {
    let mut input = String::new();
    loop {
        write!(output, "\t Enter your name: ")?;
        output.flush()?;
        input.clear();
        if reader.read_line(&mut input)? == 0 {
            return Ok(None);
        }
        let name = input.trim();
        if !name.is_empty() && !name.chars().any(char::is_control) {
            return Ok(Some(name.to_owned()));
        }
        writeln!(output, "\t Please enter a name without control characters.")?;
    }
}

fn send_message(stream: &mut impl Write, username: &str, message: &str) -> io::Result<()> {
    writeln!(
        stream,
        "{}: {}",
        username,
        message.trim_end_matches(['\r', '\n'])
    )
}

// Function to start the server
// The server listens for incoming connections and spawns a new thread for each client
fn start_server(address: &str) {
    let listener = TcpListener::bind(address).expect("Could not bind :-("); // Bind to the specified address

    // println!("\t Server listening on {}", address);
    let msg = format!("\t Server listening on {address}");
    colour_print(&msg, "green"); // print in green

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("\t New connection: {}", stream.peer_addr().unwrap()); // Log the new connection
                thread::spawn(|| handle_client(stream)); // Handle the client in a new thread
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e); // Handle connection errors
            }
        }
    }
}

// Function to start the client
// The client connects to the server and allows the user to send messages
fn start_client(address: &str) {
    let mut stream = TcpStream::connect(address).expect("  Could not connect to server"); // Connect to the server
    println!("\t Connected to server at {}", address);

    let stdin = io::stdin(); // Standard input for user input
    let mut stdin = stdin.lock();
    let Some(username) =
        read_username(&mut stdin, &mut io::stdout()).expect("Failed to read user name")
    else {
        return;
    };
    let mut input = String::new(); // Buffer to store user input

    loop {
        print!("\t Enter a message: "); // Prompt the user for input
        io::stdout().flush().unwrap(); // Ensure the prompt is displayed immediately
        input.clear(); // Clear the input buffer
        if stdin.read_line(&mut input).expect("Failed to read message") == 0 {
            break;
        }

        if input.trim() == "exit" {
            // Exit the loop if the user types "exit"
            send_message(
                &mut stream,
                &username,
                "Your correspondent has exited the connection ...",
            )
            .expect("Failed to send message :-("); // Send the message to the server
            break;
        }

        send_message(&mut stream, &username, &input).expect("Failed to send message :-("); // Send the message to the server
    }
}

#[cfg(test)]
mod tests {
    use super::{read_username, send_message};
    use std::io::Cursor;

    #[test]
    fn username_reprompts_for_invalid_input_and_trims_whitespace() {
        let mut input = Cursor::new(b" \ninvalid\x1bname\n Alice \r\n");
        let mut output = Vec::new();

        assert_eq!(
            read_username(&mut input, &mut output).unwrap().as_deref(),
            Some("Alice")
        );
        assert_eq!(
            String::from_utf8(output)
                .unwrap()
                .matches("Please enter")
                .count(),
            2
        );
    }

    #[test]
    fn username_eof_exits_without_a_name() {
        let mut input = Cursor::new(b"");
        assert_eq!(read_username(&mut input, &mut Vec::new()).unwrap(), None);
    }

    #[test]
    fn messages_include_the_name_and_one_line_ending() {
        let mut output = Vec::new();
        send_message(&mut output, "Alice", "Hello!\r\n").unwrap();
        send_message(&mut output, "Bob", "Goodbye").unwrap();
        assert_eq!(output, b"Alice: Hello!\nBob: Goodbye\n");
    }
}

// Main function to parse command-line arguments and start the appropriate mode
fn main() {
    // Display version information from the toml file
    toml_extract::main();

    let args: Vec<String> = env::args().collect(); // Collect command-line arguments

    if args.len() < 3 {
        eprintln!("\t Modes: server, client");
        eprintln!("\t Usage: {} <mode> <address>", args[0]); // Print usage instructions
        if let Some(ip) = get_local_ip() {
            println!("\t Your local IP address is: {}", ip); // Display the local IP address
            colour_print("\n\t Sample commands to run the server and client:", "cyan");
            let msg = format!("\t   {} server {ip}:8080", args[0]);
            colour_print(&msg, "green"); // Print the server command in green

            let msg = format!("\t   {} client {ip}:8080", args[0]);
            colour_print(&msg, "green"); // Print the server command in green

        // println!("\t Server command: {} server {ip}:8080",args[0]); // Provide an example usage
        // println!("\t Client command: {} client {ip}:8080",args[0]); // Provide an example usage
        } else {
            println!("\t Could not determine your local IP address. :-("); // Handle failure to determine IP
        }
        return;
    }

    let mode = &args[1]; // First argument specifies the mode (server or client)
    let my_address = &args[2]; // Second argument specifies the address (IP:port)

    match mode.as_str() {
        "server" => start_server(my_address), // Start the server if mode is "server"
        "client" => start_client(my_address), // Start the client if mode is "client"
        _ => eprintln!("  Invalid mode. Use 'server' or 'client'."), // Handle invalid mode
    }
}
