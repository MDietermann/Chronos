//! This module provides helper functions for the command-line interface (CLI).

/// Prints a formatted CLI header with the given message.
pub fn cli_header(message: String) {
    let message_length: usize = message.len();
    let mut border: String = format!("+-");
    let message_bordered: String = format!("| {message} |");
    for _ in 0..message_length {
        border = border + "-";
    }
    border = border + "-+";

    let final_header_message: String = format!("\n{}\n{}\n{}", border, message_bordered, border);

    println!("{final_header_message}");
}
