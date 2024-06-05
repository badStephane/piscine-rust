#!/bin/bash

# Prompt the user for the name
read -p "Enter the name of the directory: " name

# Change directory to the specified directory
cd "$name"

if [ $? -ne 0 ]; then
    echo "Error changing directory to '$name'."
    exit 1
fi

# Execute cargo clean
cargo clean

if [ $? -ne 0 ]; then
    echo "Error executing 'cargo clean'."
    exit 1
fi

# Change back to the original directory
cd ..

if [ $? -ne 0 ]; then
    echo "Error changing back to the original directory."
    exit 1
fi

# Execute Git commands
git add "$name"

if [ $? -ne 0 ]; then
    echo "Error adding the directory."
    exit 1
fi

git commit -m "$name"

if [ $? -ne 0 ]; then
    echo "Error committing."
    exit 1
fi

git push

if [ $? -ne 0 ]; then
    echo "Error pushing."
    exit 1
fi

echo "Changes have been successfully pushed."
