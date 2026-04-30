# katalon-taskapi-dwiky-al-asyam

Project ini dibuat untuk tugas API Automation Testing menggunakan Katalon Studio. API yang digunakan adalah FakeRESTAPI dengan kategori **Activities**.

## API yang Diuji

Base URL:

```
https://fakerestapi.azurewebsites.net/api/v1
```

Kategori yang dipilih: **Activities**

Endpoint yang digunakan:

| No | Method | Endpoint | Test Case | Tujuan Pengujian |
|---|---|---|---|---|
| 1 | GET | `/Activities` | TC_01_GET_All_Activities | Memastikan API berhasil menampilkan seluruh data Activities |
| 2 | GET | `/Activities/{id}` | TC_02_GET_Activity_By_ID | Memastikan API berhasil menampilkan data Activity berdasarkan ID |
| 3 | POST | `/Activities` | TC_03_POST_Create_Activity | Memastikan API dapat menerima request untuk membuat data Activity |
| 4 | PUT | `/Activities/{id}` | TC_04_PUT_Update_Activity | Memastikan API dapat menerima request untuk memperbarui data Activity |
| 5 | DELETE | `/Activities/{id}` | TC_05_DELETE_Activity | Memastikan API dapat menerima request untuk menghapus data Activity |

## Struktur Project

```
Object Repository
└── Activities
    ├── GET All Activities
    ├── GET Activity by ID
    ├── POST Create Activity
    ├── PUT Update Activity
    └── DELETE Activity

Test Cases
├── TC_01_GET_All_Activities
├── TC_02_GET_Activity_By_ID
├── TC_03_POST_Create_Activity
├── TC_04_PUT_Update_Activity
└── TC_05_DELETE_Activity

Test Suites
└── TS_API_Activities
```

## Global Variable

Project ini menggunakan Global Variable agar endpoint lebih mudah dikelola.

| Variable | Value |
|---|---|
| baseUrl | `https://fakerestapi.azurewebsites.net/api/v1` |

## Verifikasi yang Dilakukan

Beberapa verifikasi yang digunakan dalam project ini:

- Memastikan response status code bernilai `200`.
- Memastikan response body tidak kosong untuk GET All Activities.
- Memastikan field `id`, `title`, dan `completed` sesuai dengan expected result.
- Memastikan request POST, PUT, dan DELETE berhasil diproses oleh server.

## Cara Menjalankan Project

1. Buka Katalon Studio.
2. Pilih menu **File > Open Project**.
3. Pilih file project `katalon-taskapi-dwiky-al-asyam.prj`.
4. Buka folder **Test Suites**.
5. Jalankan `TS_API_Activities`.
6. Pastikan seluruh test case mendapatkan status **Passed**.

## Kesimpulan

Berdasarkan pengujian yang dilakukan, endpoint pada kategori Activities dapat diakses menggunakan method GET, POST, PUT, dan DELETE. Setiap test case telah diberikan assertion untuk memastikan status code dan response body sesuai dengan expected result.
