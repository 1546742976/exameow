# 配置 AI 模型

先用 `exameow call get_config --json '{}'` 检查端点和模型名。该工具隐藏密钥。需要更新时使用 `set_config`，端点可以是本机、局域网或公网的 OpenAI 兼容 HTTP 或 HTTPS 地址。连接失败时检查服务地址、模型名和可选密钥。使用公网接口时，AI 请求会把处理所需的内容发给该服务。

```sh
exameow call set_config --json '{"endpoint":"http://127.0.0.1:11434/v1","model":"your-local-model"}'
exameow call list_models --json '{}'
```
