use pnet::datalink::{self};
use pnet::datalink::Channel::Ethernet;

fn main() {
    let interfaces = datalink::interfaces();

    let interface = interfaces.into_iter().filter(|iface| iface.is_up()).next().unwrap();
    println!("使用するインターフェイス: {}",interface);


    let (_,mut rx) = match datalink::channel(&interface, Default::default()) {
        Ok(Ethernet(tx,rx)) => (tx,rx),
        Ok(_) => panic!("未対応のチャンネルタイプです"),
        Err(e) => panic!("チャンネルの作成に失敗しました: {}", e)
    };

    loop {
        match rx.next() {
            Ok(packet) => {
                println!("{} バイトのパケットを受信しました", packet.len());

                for (i, byte) in packet.iter().enumerate() {
                    print!("{:02x} ", byte);

                    if (i+1) %16 == 0 {
                        println!();
                    }
                }
            },
            Err(e) => {
                eprintln!("パケットの読み込みに失敗しました: {}", e);
            }
        }
    }
}
