# Naskah Singkat Video Recording

Halo, perkenalkan saya Dwiky Al Asyam. Pada video ini saya akan menjelaskan tugas API Automation Testing menggunakan Katalon Studio.

Project ini menggunakan Public API dari FakeRESTAPI dengan kategori Activities. Method yang saya uji adalah GET, POST, PUT, dan DELETE.

Pertama, saya membuat Global Variable bernama baseUrl yang berisi URL https://fakerestapi.azurewebsites.net/api/v1 agar endpoint lebih mudah digunakan.

Kemudian pada Object Repository, saya membuat folder Activities yang berisi request GET All Activities, GET Activity by ID, POST Create Activity, PUT Update Activity, dan DELETE Activity.

Setelah itu saya membuat lima Test Case. Test case pertama digunakan untuk mengambil semua data Activities. Test case kedua digunakan untuk mengambil data berdasarkan ID. Test case ketiga digunakan untuk membuat data Activity. Test case keempat digunakan untuk memperbarui data Activity. Test case kelima digunakan untuk menghapus data Activity.

Pada setiap test case, saya menambahkan verifikasi status code 200 dan beberapa validasi response body seperti id, title, dan completed.

Terakhir, semua test case saya masukkan ke dalam Test Suite bernama TS_API_Activities, lalu saya jalankan. Hasilnya seluruh test case berhasil dijalankan dan statusnya Passed.

Sekian penjelasan dari saya. Terima kasih.
