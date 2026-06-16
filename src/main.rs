use pnet::datalink::Channel::Ethernet;
use pnet::datalink::{self};

#[derive(Debug)]
struct EthernetFrame {
    destination_mac_address: [u8; 6],
    source_mac_address: [u8; 6],
    ethernet_type: [u8; 2],
}

fn main() {
    let interfaces = datalink::interfaces();

    let interface = interfaces
        .into_iter()
        .filter(|iface| iface.is_up())
        .next()
        .unwrap();
    println!("使用するインターフェイス: {}", interface);

    let (_, mut rx) = match datalink::channel(&interface, Default::default()) {
        Ok(Ethernet(tx, rx)) => (tx, rx),
        Ok(_) => panic!("未対応のチャンネルタイプです"),
        Err(e) => panic!("チャンネルの作成に失敗しました: {}", e),
    };

    loop {
        match rx.next() {
            Ok(packet) => {
                println!("{} バイトのパケットを受信しました", packet.len());

                if packet.len() >= 14 {
                    let frame = EthernetFrame {
                        destination_mac_address: packet[0..6].try_into().unwrap(),
                        source_mac_address: packet[6..12].try_into().unwrap(),
                        ethernet_type: packet[12..14].try_into().unwrap(),
                    };

                    println!(
                        "宛先: {:02x?}, 送信元: {:02x?}, タイプ: {:02x?}",
                        frame.destination_mac_address,
                        frame.source_mac_address,
                        frame.ethernet_type
                    );
                }

                for (i, byte) in packet.iter().enumerate() {
                    print!("{:02x} ", byte);

                    if (i + 1) % 16 == 0 {
                        println!();
                    }
                }
            }
            Err(e) => {
                eprintln!("パケットの読み込みに失敗しました: {}", e);
            }
        }
    }
}
