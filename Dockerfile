# Brug officiel Rust image til at bygge
FROM rust:latest AS builder

# Arbejdsmappe inde i containeren
WORKDIR /app

# Kopier hele projektet
COPY . .

# Compile programmet i release mode
RUN cargo build --release

# Kør programmet
CMD ["./target/release/PrimtalsberegningRust"]
