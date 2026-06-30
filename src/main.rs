use clap::Parser;


#[derive(Parser)]
#[command(name = "Transaction Decoder")]
#[command(version = "1.0")]
#[command(about = "Bitcoin Transaction Decoder", long_about = None)]
struct Cli {
    #[arg(
        required = true,
        help = "(string, required) Raw transaction hex"
    )]
    transaction_hex:String,
}


fn main() {
    // let transaction_hex = "0100000001022be31126c75d4981929d39ce893cfaf626f895cb81394baea20b5fba0552f7010000008a4730440220020f7b2fa843cfb66b75677806518bd4c397227848bede010cc7e3893119df6002200e704dbec3fc0866899944ec31a6875b300918b79d55fb3e0be1679a7ef9d6e401410487fa02f27cc30c782ff3bf81de44efdf648c4d78d6b61cd9062630d6e9601e83477bdf8499f002631871e3d264e0160fbdaf0a635206175631220ac0aca50791ffffffff02b2012e00000000001976a91407058946275a1bdeb2660e7cef182bb45172012988acb416aa00000000001976a914069eb18fef2b66db332b4bc09f1035bf9f083ef988ac00000000";
    let cli = Cli::parse();
    match transaction_decoder::decode(cli.transaction_hex) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("{}", e),
    }
}
