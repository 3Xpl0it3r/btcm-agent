Gaia api文档地址: https://huggingface.co/docs/dataset-viewer/main/en/quick_start?code=python#download-slices-of-a-dataset

## gaia测试学习 Bili <使用Rust开发Ai agent>

## 下载数据集
```python
import requests
API_URL = "https://datasets-server.huggingface.co/rows?dataset=cornell-movie-review-data/rotten_tomatoes&config=default&split=train&offset=150&length=10"
def query():
    response = requests.get(API_URL)
    return response.json()
data = query()
```


