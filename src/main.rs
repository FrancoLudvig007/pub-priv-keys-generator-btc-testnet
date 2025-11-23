use bitcoin::Network;
use bitcoin::Address;
// Importamos thread_rng através do crate secp256k1, que é onde ele está acessível
// no escopo da nossa aplicação sem adicionar 'rand' explicitamente.
use secp256k1::rand::thread_rng; 
use secp256k1::Secp256k1;


fn main() {
    println!("=== Gerador Simples de Endereço Bitcoin em Rust (Final) ===");
    
    // 1. Inicializa o contexto para a criptografia secp256k1
    let s = Secp256k1::new();
    
    // 2. Gera um par de chaves (Privada e Pública) aleatoriamente
    // Usamos thread_rng importado do secp256k1::rand
    let (seckey, pubkey_secp) = s.generate_keypair(&mut thread_rng());

    // 3. Converte o tipo de chave pública
    // Converte de secp256k1::PublicKey para bitcoin::PublicKey
    let pubkey_bitcoin = bitcoin::PublicKey::new(pubkey_secp);

    // 4. Define a rede
    let network = Network::Testnet; 
    
    // 5. Gera o endereço Bitcoin (P2PKH)
    let address = Address::p2pkh(&pubkey_bitcoin, network);

    // 6. Exibe os resultados
    println!("---");
    println!("Rede: {:?}", network);
    println!("---");
    println!("* Chave Privada (SecretKey): {}", seckey.display_secret());
    println!("* Chave Pública (PublicKey - Comprimida): {}", pubkey_bitcoin);
    println!("---");
    println!("* Endereço Bitcoin (P2PKH): {}", address);
    println!("   -> Este endereço é válido para a Testnet. Você pode testá-lo usando um 'faucet' de Testnet.");
    println!("===");
}