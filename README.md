# Datadog CLI

[English](README.en.md) · [명령 참조](docs/command-reference.md) · [변경 내역](CHANGELOG.md)

Datadog의 로그·메트릭·트레이스·운영 리소스를 터미널과 AI 에이전트에서 조회하는 Rust CLI입니다.
**조회만 합니다.** Datadog 리소스를 변경하거나 자격증명을 반환하는 명령은 없습니다.

```mermaid
flowchart LR
    user["사용자 · AI 에이전트"] --> cli(["datadog-cli"])
    cli --> cmd["<b>전용 명령</b><br/>logs · metrics · spans …"]
    cli --> query["<b>query</b><br/>API 조회 900여 개"]
    cli --> mcp["<b>mcp</b><br/>전문 도구 300여 개<br/>DBM · 프로파일링 · Kubernetes …"]
    cmd --> api[("Datadog API")]
    query --> api
    mcp --> server[("Datadog MCP 서버")]
```

전용 명령에서 먼저 찾고, 없으면 `query`, 그래도 없으면 `mcp`를 사용합니다.

## 설치

```bash
# 최신 버전 (Linux · macOS)
curl -fsSL https://raw.githubusercontent.com/junyeong-ai/datadog-cli/main/scripts/install.sh | bash

# 특정 버전
curl -fsSL https://raw.githubusercontent.com/junyeong-ai/datadog-cli/main/scripts/install.sh | DATADOG_CLI_VERSION=0.13.0 bash

# 소스 빌드 (Rustup과 C 빌드 도구 필요)
git clone https://github.com/junyeong-ai/datadog-cli
./datadog-cli/scripts/install.sh --source
```

Windows(x86_64)는 [Releases](https://github.com/junyeong-ai/datadog-cli/releases)의 ZIP을 받아 설치합니다.

| 설치 항목 | 기본 위치 | 변경 |
| --- | --- | --- |
| 바이너리 | `~/.local/bin` | `INSTALL_DIR` |
| [에이전트 스킬](.claude/skills/datadog-query/SKILL.md) | `~/.claude/skills/datadog-query` | `DATADOG_CLI_SKILL_DIR` |

> [!WARNING]
> 이미 설치된 스킬은 백업 없이 교체합니다. 직접 수정했다면 먼저 복사해 두세요.

Claude Code에서 이 스킬은 `datadog-cli`와 `jq` 실행을 미리 허용합니다. 다른 에이전트에서 쓰려면 스킬 폴더를 그 에이전트의 스킬 디렉터리에 복사합니다.

제거할 때는 저장소의 `scripts/uninstall.sh`를 실행합니다. 설치 위치를 바꿨다면 같은 환경 변수를 지정합니다.

## 시작하기

```bash
datadog-cli config init    # ~/.config/datadog-cli/config.toml 생성
datadog-cli config edit    # api_key와 app_key 입력
datadog-cli logs search "service:api status:error" --from 1h
```

키 대신 토큰이나 브라우저 로그인을 쓰려면 [인증](#인증)을 참고하세요.

## 전용 명령

| 조회 대상 | 예시 (앞에 `datadog-cli`를 붙입니다) |
| --- | --- |
| 로그 검색 | `logs search "service:api status:error"` |
| 로그 집계 · 추이 | `logs aggregate "status:error" --group-by service`<br>`logs timeseries "status:error" --from 24h --interval 1h` |
| 메트릭 | `metrics "avg:system.cpu.user{*}.rollup(avg, 3600)"` |
| 메트릭 수식 · 단일 값 | `timeseries "sum:errors{*}" "sum:hits{*}" --formula "a / b * 100"`<br>`scalar "avg:system.cpu.user{*} by {host}"` |
| APM 스팬 · 서비스 | `spans "service:api status:error"`<br>`services --owner platform-team` |
| RUM · 에러 추적 | `rum "@type:error"`<br>`error-tracking search "service:api"` |
| 모니터 · 다운타임 · 이벤트 | `monitors list`<br>`downtimes --current-only`<br>`events "source:alert status:error"` |
| 인시던트 · SLO | `incidents list`<br>`slo list --query checkout` |
| 대시보드 · 호스트 · 팀 | `dashboards list`<br>`hosts --filter "env:production"`<br>`teams --keyword platform` |
| 감사 로그 · LLM | `audit "@action:login"`<br>`llm-obs --ml-app chatbot --span-kind llm` |

전체 옵션은 `datadog-cli COMMAND --help`나 [명령 참조](docs/command-reference.md)에 있습니다.

### 시간 지정

`--from`과 `--to`는 세 가지 형식을 받습니다.

| 형식 | 예시 | 주의 |
| --- | --- | --- |
| 상대 시간 | `15m` `1h` `7d` `now-1h` | 항상 과거를 뜻합니다 |
| 절대 시각 | `2026-01-15T09:00:00+09:00` | UTC 오프셋이 필요합니다 |
| Unix 시각 | `1768435200` | 밀리초가 아니라 **초**입니다 |

상대 시간은 실행할 때마다 기준이 달라집니다. 결과를 서로 비교하거나 다음 페이지를 읽을 때는 앞선 결과의 `.meta.time_range`에 있는 `from`과 `to`를 그대로 지정하세요.

## 그 밖의 API와 MCP 도구

| 단계 | API 조회 | MCP 전문 도구 |
| --- | --- | --- |
| 1. 찾기 | `capabilities list --search container` | `mcp list --search kafka` |
| 2. 입력 확인 | `capabilities show v2.ListContainers` | `mcp show TOOL` |
| 3. 실행 | `query v2.ListContainers` | `mcp call TOOL --input '{}'` |

`capabilities`와 `mcp list`는 인증 없이 동작합니다. 입력은 JSON으로 전달합니다.

```bash
datadog-cli query v1.GetMetricMetadata --input '{"path":{"metric_name":"system.cpu.user"}}'
datadog-cli query v2.SearchCIAppPipelineEvents --from 1h --max-pages 3
```

- `query`의 `.data`는 API 응답 원본입니다. 출력을 정리하는 전용 명령과 `jq` 경로가 다릅니다.
- 입력은 보내기 전에 스키마로 검증하며, 이름이 틀린 필드는 거부합니다.
- `query`는 기본으로 60초, 4회 호출, 8 MiB까지 실행합니다. `--deadline`, `--max-calls`, `--max-bytes`로 바꿉니다.
- 목록에 있어도 조직의 제품 사용 여부와 권한에 따라 실패할 수 있습니다.
- 제외한 API와 이유는 `capabilities list --all`로, 선정 기준은 [명세와 지원 정책](api/README.md)에서 확인합니다.

## 인증

| 방식 | 필요한 값 | 적합한 상황 |
| --- | --- | --- |
| `api-keys` | `DD_API_KEY`와 `DD_APP_KEY` | 일반 사용. 무인 실행에는 서비스 계정 키 |
| `token` | `DD_TOKEN` (PAT · SAT · OAuth 액세스 토큰) | 무인 실행에는 SAT |
| `oauth` | [Pup 2.0+](https://github.com/DataDog/pup)에 로그인한 세션 | 키를 만들지 않고 브라우저로 로그인 |

방식은 `--auth-method`, 전역 설정의 `[auth].method` 순으로 정합니다. 둘 다 없으면 토큰을 쓰고, 토큰도 없으면 API 키를 씁니다.
선택한 방식이 실패하면 멈춥니다. 다른 키나 세션으로 바꿔 시도하지 않습니다.

### OAuth 설정

```bash
pup auth login --site datadoghq.com --org cli-read --scopes timeseries_query,logs_read_data
```

```toml
# ~/.config/datadog-cli/config.toml
site = "datadoghq.com"    # 로그인한 사이트와 같아야 합니다

[auth]
method = "oauth"
pup_org = "cli-read"      # Pup 세션 이름입니다. 실제 조직은 브라우저에서 선택합니다
```

API마다 필요한 scope는 `capabilities show OPERATION`의 `.data.security`에 있습니다.

## 설정

아래로 갈수록 우선합니다. 같은 항목만 덮어쓰고 나머지는 물려받습니다.

| 순서 | 출처 | 참고 |
| --- | --- | --- |
| 1 | `~/.config/datadog-cli/config.toml` | `[auth]`는 이 파일에서만 지정합니다 |
| 2 | `.datadog.toml` | 현재 디렉터리부터 상위로 올라가며 처음 찾은 파일입니다 |
| 3 | `DD_SITE`, `DD_TAG_FILTER`와 위의 자격증명 변수 | `.env` 파일은 읽지 않습니다 |
| 4 | `--site`, `--format` 등 명령 옵션 | 자격증명은 옵션으로 받지 않습니다 |

자격증명은 예외입니다. 우선하는 출처에 키만 지정하면 먼저 읽은 출처의 토큰은 무시합니다.

```bash
datadog-cli config show    # 비밀 값을 가린 최종 설정
datadog-cli config path    # config edit가 여는 파일. 프로젝트 파일이 있으면 그 파일입니다
```

- 지원 사이트는 [명령 참조](docs/command-reference.md#supported-sites)에 있습니다.
- `tag_filter`는 출력할 태그만 고릅니다. 검색 결과를 거르지 않습니다.
- 일시적인 네트워크 오류와 HTTP 408·429·5xx는 자동으로 재시도합니다. 서버가 30초 넘게 기다리라고 하면 바로 실패합니다.
- HTTP(S) 프록시 설정을 따릅니다.

## 출력

| `--format` | 내용 |
| --- | --- |
| `json` (기본) | 데이터, 페이지 정보, 메타데이터 |
| `jsonl` | 항목만 한 줄에 하나씩. 페이지 정보와 메타데이터는 빠집니다 |
| `table` | 터미널에서 읽기 위한 표 |

> [!IMPORTANT]
> 종료 코드가 0이어도 일부 결과만 왔을 수 있습니다. stderr의 경고나 `.meta.api`를 확인하세요.

### 다음 페이지

목록은 한 페이지씩 반환합니다. `.pagination`의 값을 같은 이름의 옵션으로 넘깁니다.

```bash
datadog-cli spans "service:api" --limit 100 --format json > page.json
jq -r '.pagination.next_cursor // empty' page.json    # 이 값을 --cursor로 전달합니다
```

API에 따라 `next_offset`과 `--offset`, `next_page`와 `--page`를 씁니다. 값이 `null`이면 마지막 페이지입니다. `total_count`가 `null`이면 전체 건수를 알 수 없다는 뜻입니다.

### 종료 코드

| 코드 | 의미 | 코드 | 의미 |
| --- | --- | --- | --- |
| `0` | 성공 | `5` | 요청 한도 초과 |
| `1` | 입력·설정 오류 | `6` | 네트워크 오류·시간 초과 |
| `2` | 명령 문법 오류 | `7` | 예상과 다른 응답 형식 |
| `3` | 자격증명·인증·권한 | `130` | Ctrl+C |
| `4` | API 오류 | | |

`--error-format json`은 오류를 stderr에 JSON 한 줄로 출력합니다. `.error.kind`로 자격증명 없음(`credentials`), 인증 거부(`authentication`), 권한 부족(`permission_denied`)을 구분합니다.

## 개발

개발 규칙과 검사 명령은 [AGENTS.md](AGENTS.md)에 있습니다.
