use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

pub const BUFFER_SIZE: usize = 64 * 1024;

// -----------------------------------------------------------------------------
// MyBufReader
// -----------------------------------------------------------------------------

#[allow(dead_code)]
pub struct MyBufReader {
    buffer: [u8; BUFFER_SIZE],
    position: usize,
    capacity: usize,
    file: File,

    // TODO: добавьте необходимые поля для буферизации чтения
    // возможно, вам понадобится что-то вроде:
    // поле для хранения данных, прочитанных из файла, но ещё не отданных пользователю,
    // или позиция внутри этого буфера, откуда отдавать следующий байт.
    // ну и возможно что-то ещё, что поможет вам реализовать read_byte() эффективно
}

impl MyBufReader {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::open(path);
        match file {
            Ok(file) => {
                Ok(MyBufReader {
                    buffer: [0; BUFFER_SIZE],
                    position: 0,
                    capacity: 0,
                    file,
                })
            }
            _ => {
                panic!("Unable to open file")
            }
        }
    }

    pub fn read_byte(&mut self) -> io::Result<Option<u8>> {
        if self.capacity == 0 || self.position == BUFFER_SIZE {
            self.fill_buffer();
        }

        if self.capacity == 0 || self.position == self.capacity {
            return Ok(None);
        }

        let result = self.buffer[self.position];

        self.position += 1;

        Ok(Some(result))
    }

    fn fill_buffer(&mut self) -> usize {
        let read_bytes = self.file.read(&mut self.buffer);
        match read_bytes {
            Ok(_) => {
                self.capacity = read_bytes.unwrap();
                self.position = 0;
                self.capacity
            }
            Err(_) => {
                panic!("Unable to read from file")
            }
        }
    }
}

// -----------------------------------------------------------------------------
// MyBufWriter
// -----------------------------------------------------------------------------

pub struct MyBufWriter {
    buffer: [u8; BUFFER_SIZE],
    capacity: usize,
    file: File,
    // TODO: добавьте необходимые поля для буферизации записи
    // наверное, вам понадобится буфер для хранения данных, которые пользователь уже передал в
    // write_buffered(),
    // но ещё не записал в файл, и, конечно же, еще какие-то поля для работы с файлом
}

impl MyBufWriter {
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::create(path);
        match file {
            Ok(file) => {
                Ok(MyBufWriter {
                    buffer: [0; BUFFER_SIZE],
                    capacity: 0,
                    file,
                })
            }
            _ => {
                panic!("Unable to create file")
            }
        }
    }

    // todo: rename to `write`
    pub fn write_buffered(&mut self, data: &[u8]) -> io::Result<()> {
        if self.capacity == BUFFER_SIZE {
            self.write();
        }

        let data_len = data.len();
        let mut written = 0;
        while data_len > written {
            let effective_buf_len = std::cmp::min(BUFFER_SIZE - self.capacity, data_len - written);

            let free = &mut self.buffer[self.capacity..self.capacity + effective_buf_len];

            free.copy_from_slice(&data[written..written + effective_buf_len]);

            written += effective_buf_len;
            self.capacity += effective_buf_len;

            if self.capacity == BUFFER_SIZE {
                self.write();
            }
        }

        Ok(())
    }

    // todo: rename to `write_buffered`
    pub fn flush(&mut self) -> io::Result<()> {
        self.write();
        // TODO: эта функция должна записать в файл все данные, которые сейчас лежат во внутреннем
        // буфере, верно? И после этого внутренний буфер должен быть пустым, готовым для новых
        // данных от пользователя.
        // но пока что просто заглушка, чтобы код компилировался, вам нужно реализовать эту функцию
        Ok(())
    }

    pub fn close(mut self) -> io::Result<()> {
        self.flush()
    }

    fn write(&mut self) {
        let write_bytes = self.file.write(&self.buffer[..self.capacity]);
        match write_bytes {
            Ok(_) => {
                self.capacity = 0;
            }
            Err(_) => {
                panic!("Unable to write to file")
            }
        }
    }
}

impl Drop for MyBufWriter {
    fn drop(&mut self) {
        // Ошибку из Drop вернуть нельзя.
        // Поэтому в реальном коде лучше явно вызывать close() или flush().
        let _ = self.flush();
    }
}

// -----------------------------------------------------------------------------
// Медленная версия
// -----------------------------------------------------------------------------

pub fn copy_slow(input: impl AsRef<Path>, output: impl AsRef<Path>) -> io::Result<u64> {
    let mut input = File::open(input)?;
    let mut output = File::create(output)?;

    let mut copied = 0;
    let mut byte = [0u8; 1];

    loop {
        let n = input.read(&mut byte)?;
        if n == 0 {
            break;
        }

        output.write_all(&byte[..n])?;
        copied += n as u64;
    }

    output.flush()?;

    Ok(copied)
}

// -----------------------------------------------------------------------------
// Быстрая версия
// -----------------------------------------------------------------------------
// copy_fast специально тоже использует побайтный API.
// Разница должна быть не в коде копирования, а в реализации MyBufReader и MyBufWriter
// эту функцию не нужно менять, она должна работать с любыми реализациями MyBufReader и MyBufWriter,
// которые вы сделаете
pub fn copy_fast(input: impl AsRef<Path>, output: impl AsRef<Path>) -> io::Result<u64> {
    let mut reader = MyBufReader::open(input)?;
    let mut writer = MyBufWriter::create(output)?;

    let mut copied = 0;

    while let Some(byte) = reader.read_byte()? {
        writer.write_buffered(&[byte])?;
        copied += 1;
    }

    writer.close()?;

    Ok(copied)
}

pub const RECORD_SIZE: usize = 10;

pub fn make_record(index: usize) -> [u8; RECORD_SIZE] {
    let mut record = [0u8; RECORD_SIZE];

    (0..RECORD_SIZE).for_each(|i| {
        record[i] = ((index + i) % 251) as u8;
    });

    record
}

pub fn generate_input_file(path: impl AsRef<Path>, records: usize) -> io::Result<()> {
    let mut file = File::create(path)?;

    for i in 0..records {
        let record = make_record(i);
        file.write_all(&record)?;
    }

    file.flush()?;

    Ok(())
}
