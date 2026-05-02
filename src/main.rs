use fast_qr::qr::QRBuilder;

fn main() {
    

    // Generate a Qrcode
    let qrcode = QRBuilder::new("https://chain.link/hackathon")
        .build()
        .unwrap();


    // qrcode.save("qrcode.png").unwrap();

    qrcode.print();
}
