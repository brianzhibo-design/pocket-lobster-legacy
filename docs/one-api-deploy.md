# one-api 部署指南（口袋龙虾后端）

## 一、服务器准备

推荐：腾讯云/阿里云轻量服务器，2核4G，~¥100/月

## 二、Docker 一键部署

```bash
# 1. 安装 Docker（如果没有的话）
curl -fsSL https://get.docker.com | sh

# 2. 启动 one-api
docker run -d --restart always \
  --name one-api \
  -p 3000:3000 \
  -e SQL_DSN="file:/data/one-api.db" \
  -e SESSION_SECRET="$(openssl rand -hex 32)" \
  -e INITIAL_ROOT_TOKEN="sk-your-root-token" \
  -v /opt/one-api:/data \
  justsong/one-api

# 3. 访问管理后台
# http://你的服务器IP:3000
# 默认账号: root
# 默认密码: 123456（登录后立即修改！）
```

## 三、配置上游渠道（添加 DeepSeek API）

1. 登录管理后台
2. 左侧菜单 → 渠道管理 → 添加渠道
3. 配置：
   - 名称：DeepSeek
   - 类型：OpenAI
   - 地址：https://api.deepseek.com
   - 密钥：你的 DeepSeek API Key
   - 模型：deepseek-chat, deepseek-reasoner

## 四、为 U 盘用户创建 Token

1. 用户管理 → 创建用户组 "free"（免费）和 "paid"（付费）
2. 令牌管理 → 批量创建令牌
3. 每个 U 盘预置一个唯一 Token
4. Token 格式示例：sk-pl-xxxxxxxxxxxx

## 五、配额设置

- 免费用户：每月 50 万 token
- 付费基础版：每月 200 万 token
- 付费专业版：每月 500 万 token

## 六、域名配置（推荐）

```bash
# 用 Nginx 反代 + SSL
apt install nginx certbot python3-certbot-nginx

# Nginx 配置
server {
    server_name api.pocket-lobster.com;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_buffering off;
        proxy_cache off;
        chunked_transfer_encoding on;
    }
}

# 申请 SSL 证书
certbot --nginx -d api.pocket-lobster.com
```

## 七、充值流程（初期手动）

1. 用户额度用完 → 应用内弹出提示
2. 用户微信联系你 → 转账
3. 你在 one-api 后台给对应用户加额度
4. 后期可接入自动支付（one-api 支持充值码）

## 八、监控

- one-api 自带用量仪表盘
- 关注：每日 token 消耗、活跃用户数、渠道余额
- 设置渠道余额预警，避免欠费断服
