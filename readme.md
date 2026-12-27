## 下载
```shell
git clone https://github.com/3Xpl0it3r/btcm-agent.git
cargo build --release
```


## 运行
```bash
# 不带session(agnt 自己创建一个新的session)
./target/debug/btcm-agent "问题"

# 带session
./target/debug/btcm-agent -s "<sessionid>" "问题"
```

## Gaia测试
```bash
cargo build -p gaia-eval 
./target/debug/gaia-eval
```


