# 配置本机模型

先用 `exameow call get_config --json '{}'` 检查端点和模型名。该工具隐藏密钥。需要更新时使用 `set_config`，端点必须是本机回环地址。连接失败时请用户确认同一设备上的模型服务已启动，以及端口、模型名称和可选密钥。

```sh
exameow call set_config --json '{"endpoint":"http://127.0.0.1:11434/v1","model":"your-local-model"}'
exameow call list_models --json '{}'
```
