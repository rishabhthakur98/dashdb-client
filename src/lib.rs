use std::io::{Error, ErrorKind, Result};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub struct DashDbClient {
    stream: TcpStream,
}

impl DashDbClient {

    pub async fn connect(addr: &str, password: &[u8]) -> Result<Self> {
        let mut stream = TcpStream::connect(addr).await?;


        stream.write_u8(255).await?;
        stream.write_u8(password.len() as u8).await?;
        stream.write_all(password).await?;
        stream.flush().await?;

        let response = stream.read_u8().await?;
        if response != 1 {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Authentication failed: Invalid password",
            ));
        }

        Ok(Self { stream })
    }

    pub async fn set(&mut self, key: &[u8], value: &[u8]) -> Result<()> {
        self.stream.write_u8(1).await?;
        self.stream.write_u16(key.len() as u16).await?;
        self.stream.write_u32(value.len() as u32).await?;
        self.stream.write_all(key).await?;
        self.stream.write_all(value).await?;
        self.stream.flush().await?;

        let response = self.stream.read_u8().await?;
        if response == 1 {
            Ok(())
        } else {
            Err(Error::new(ErrorKind::Other, "Failed to set key-value"))
        }
    }

    pub async fn get(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        self.stream.write_u8(2).await?;
        self.stream.write_u16(key.len() as u16).await?;
        self.stream.write_all(key).await?;
        self.stream.flush().await?;

        let response = self.stream.read_u8().await?;
        match response {
            1 => {
   
                let value_length = self.stream.read_u32().await?;
                let mut value = vec![0u8; value_length as usize];
                self.stream.read_exact(&mut value).await?;
                Ok(Some(value))
            }
            2 => {

                Ok(None)
            }
            _ => Err(Error::new(ErrorKind::InvalidData, "Invalid server response")),
        }
    }


    pub async fn delete(&mut self, key: &[u8]) -> Result<bool> {
        self.stream.write_u8(3).await?;
        self.stream.write_u16(key.len() as u16).await?;
        self.stream.write_all(key).await?;
        self.stream.flush().await?;

        let response = self.stream.read_u8().await?;
        match response {
            1 => Ok(true),  
            2 => Ok(false), 
            _ => Err(Error::new(ErrorKind::InvalidData, "Invalid server response")),
        }
    }
}