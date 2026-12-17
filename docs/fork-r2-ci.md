# Fork 的桌面 Mod CI

在自己的 Cloudflare R2 私有桶中存放游戏程序集快照，Windows 和 macOS runner 就能按 [快照锁](../bazaarplusplus-mod/build/game-libs.lock.json) 编译和测试 Mod。维护者在本机登录 Steam 并上传快照，CI 只读取已锁定的文件。

这里先跑通正式服 `online`（Steam 的 `public` 分支）。上游完整检查还需要内部预览服 `staging`、公开测试服 `ptr` 和 Android 快照。各渠道独立锁定，按实际持有的访问权限扩展矩阵。

## 私有桶与权限

1. 登录 [Cloudflare R2](https://dash.cloudflare.com/?to=/:account/r2/overview)，按提示开通服务。选择 Standard 存储，使用默认管辖区，创建名为 `bazaarplusplus-game-libs` 的桶。保持公开访问关闭。免费额度与超额费用见 [R2 计价](https://developers.cloudflare.com/r2/pricing/)。
2. 在 R2 Overview 的 Account Details 复制 **Account ID**。从同一页进入 **API Tokens → Manage → Create Account API Token**。如果表单要求选择 Zone，请回到 [R2 的令牌管理入口](https://developers.cloudflare.com/r2/api/tokens/)。
3. 创建下表两枚令牌，均选择 **Apply to specific buckets only**，只勾选刚建的桶。分别保存创建结果里的 **Token value**。仓库的 [R2 客户端](../release/r2-store.ts) 会校验账户令牌并推导 S3 密钥，无需填写 Access Key ID 或 Secret Access Key。

| 使用位置 | R2 权限 | 用途 |
| --- | --- | --- |
| 维护者本机 | Object Read & Write | 检查已有对象、上传快照和清单 |
| GitHub Actions | Object Read only | 下载快照 |

## 本机采集与上传

准备一个干净的 fork 检出，安装 [开发工具链](development.md) 中的 just、Bun 和 .NET SDK，再用有游戏访问权的 Steam 账号操作。以下命令均在仓库根目录的 Bash 中执行。

```bash
bun install --frozen-lockfile
just mod::steam-login
just mod::steam-capture windows online
just mod::steam-capture macos online
git diff -- bazaarplusplus-mod/build/game-libs.lock.json
```

在账号提示处直接回车，用手机 Steam Guard 扫描终端里最新的二维码，核对设备后批准。也可以输入账号，按提示完成密码和二次验证。登录文件默认保存在 `~/.config/bazaarplusplus/keys/steam-snapshot-login.json`。本流程将它留在本机，跳过 `just secrets-sync`。采集工具从 Steam 获取两个平台的文件，无需分别安装游戏。

核对两个 online 条目的 `gameVersion`、`buildid`、`steamBranch` 和 `sha256`。如果只有 `capturedAt` 变化，在这个干净检出里用 `git restore -- bazaarplusplus-mod/build/game-libs.lock.json` 保留原锁。若 Steam 已更新，先决定是否升级基线。沿用原锁需要对应版本的快照，升级则将新锁作为单独的变更审阅，让 CI 检出同一份锁。

用下面的子 Shell 上传，退出后读写令牌随之释放。这里直接调用发布脚本，省去上游发版所需的其他凭据。

```bash
(
  set -e
  read -rp 'Account ID: ' CLOUDFLARE_ACCOUNT_ID
  read -rsp 'R2 write token: ' CLOUDFLARE_API_TOKEN
  echo
  export CLOUDFLARE_ACCOUNT_ID CLOUDFLARE_API_TOKEN
  for platform in windows macos; do
    bun release/game-libs.ts publish --platform "$platform" --channel online
  done
)
```

## GitHub Actions 回读

在 fork 启用 Actions，进入 **Settings → Secrets and variables → Actions**。在 Variables 新建 `FORK_R2_ACCOUNT_ID`，填 Account ID。在 Secrets 新建 `FORK_R2_READ_TOKEN`，填只读令牌。单独命名可以避免其他工作流误用这组凭据。

把下面的文件保存为 `.github/workflows/online-mod.yml` 并提交到 fork 的默认分支。只在审阅过的可信分支上手动运行，保持外部 PR 的检查与私有快照隔离。即使令牌只供下载步骤使用，后续测试也能读到下载的游戏文件。

```yaml
name: Online Mod
on: workflow_dispatch
permissions:
  contents: read

jobs:
  online:
    name: Mod (${{ matrix.platform }} online)
    strategy:
      fail-fast: false
      matrix:
        include:
          - platform: windows
            runner: windows-latest
          - platform: macos
            runner: macos-26
    runs-on: ${{ matrix.runner }}
    timeout-minutes: 45
    defaults:
      run:
        shell: bash
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: oven-sh/setup-bun@0c5077e51419868618aeaa5fe8019c62421857d6 # v2
        with:
          bun-version-file: package.json
      - uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          global-json-file: bazaarplusplus-mod/global.json
      - uses: taiki-e/install-action@b1bff72f9b577aab3eca17ec2d85fb5926c2c457 # v2.90.19
        with:
          tool: just@1.58.0
      - name: Fetch and verify the online snapshot
        env:
          CLOUDFLARE_ACCOUNT_ID: ${{ vars.FORK_R2_ACCOUNT_ID }}
          CLOUDFLARE_API_TOKEN: ${{ secrets.FORK_R2_READ_TOKEN }}
        run: just mod::fetch ${{ matrix.platform }} online
      - run: just verify mod::check mod::test
      - run: just verify mod::test-performance
```

在 **Actions → Online Mod → Run workflow** 选择可信分支。两个全新 runner 上的 fetch 步骤都通过，才算确认两份快照能从 R2 下载并通过锁校验。本机已有的快照或 Steam 安装可能让 fetch 跳过下载。

- **401 / 403** 先核对 Account ID、账户级 Token value 和桶授权。上传还需要写权限。
- **找不到对象或哈希不符** 对照失败平台的锁条目，确认上传时和 CI 检出时使用相同的 SHA-256，再检查对应对象。保留锁校验，按需重新采集和上传。
