#!bin/bash
# This script adds a command to the command line interface of the system.

# Check if the target is available
if test -f "target/release/todo" ; then
    # If the target is available, add it to the command line
    echo "Adding todo command to the command line..."
    sudo ln -s "$(pwd)/target/release/todo" /usr/local/bin/todo
    echo "Todo command added successfully!"
else
    # If the target is not available, print an error message
    echo "Error: target/todo not found. Please build the project first."
fi