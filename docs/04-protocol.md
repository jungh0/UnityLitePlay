# 명령, 상태와 저장 형식

UPM ID는 `local.liteplay`, 앱 ID는 `local.liteplay.desktop`이다. 통신 식별자가 변경되어 이전 패키지와 새 앱은 연결되지 않는다.

LitePlay는 Windows에서 소유자 전용 로컬 명명 파이프 두 개를, macOS에서는 홈 디렉터리 아래 권한 0700의 `.LitePlay` 폴더에 Unix 소켓 두 개를 연다. 각 메시지는 UTF-8 JSON 한 줄이다. HTTP 엔드포인트는 없다. [신뢰 범위와 누락 가능성](07-security-and-known-issues.md)을 고려한다.

## PowerShell → LitePlay

[LitePlay.ps1](../LitePlay.ps1)은 `LitePlay.Commands.2`에 Windows에서 2초 이내 연결하고 요청 한 건을 보낸 뒤 응답 한 줄을 최대 6초 기다린다. macOS에서는 PowerShell 7로 `~/.LitePlay/commands.sock`에 연결한다. [ipc.rs](../desktop/src/ipc.rs)는 연결마다 최초 한 줄 수신과 CLI 응답 전송에 각각 4초 제한을 둔다. LitePlay가 읽는 한 줄은 최대 65,536바이트다. Unity 쪽으로 보내는 메시지는 한 건당 3초를 넘기거나 쓰기에 실패하면 해당 통신 루프를 끝낸다.

```json
{"action":"pause","project":"MyGame"}
```

PowerShell은 명령 이름을 소문자로 변환한다. 스크립트의 기본 동작은 `list`다. `activate`와 `sample` 외의 프로젝트 명령은 전체 경로나 마지막 폴더명이 대소문자 무시 비교로 정확히 한 프로젝트와 일치해야 한다. 경로 끝의 구분자를 제거하고 역슬래시를 슬래시로 변환한 뒤 소문자로 비교한다. 심볼릭 링크를 해석하지 않는다. 오프라인 항목도 비교하므로 중복되면 `list`의 전체 경로를 사용한다.

| action | 동작과 확인 방법 |
| --- | --- |
| `activate`, `sample` | 두 명령은 다음 `ready` 또는 `snapshot`에서 LitePlay 창 복원과 포커스를 요청한다. `activate`에는 프로젝트가 필요 없다. `sample`은 앱이 찾은 로컬 샘플 절대 경로와 일치할 때만 요청 번호를 올린다. 둘 다 Unity 프로세스를 시작하지 않는다. |
| `list` | 전체 프로젝트의 `path, hidden, status, scene, fps, attached, width, height` 객체 배열을 반환한다. 새 검색을 실행하지 않는다. |
| `hide`, `show` | Windows에서 해당 프로젝트의 Unity 메인 창 숨김·표시를 요청하고 `path`와 `hidden`을 반환한다. `hidden`은 LitePlay가 창에 남긴 숨김 표시이며 비동기 처리 완료 응답은 아니다. 패키지 없이도 검색된 에디터를 지원한다. |
| `logs` | 연결이 끊긴 뒤에도 해당 프로젝트의 최근 문자열 배열을 반환한다. |
| `play`, `stop` | Unity의 `isPlaying`을 켜거나 끈다. 이후 `list`에서 상태를 확인한다. |
| `restart` | 재생 중이면 SessionState의 `LitePlay.Restart`를 설정하고 정지한다. 편집 모드 진입 시 키를 지우고 모드 전환이 끝난 뒤 에디터 업데이트에서 재생한다. 이미 정지했다면 바로 재생을 요청한다. |
| `pause`, `resume` | `isPaused`를 설정하거나 해제한다. |
| `step` | CLI에서 `EditorApplication.Step()`을 호출한다. |
| `refresh` | `AssetDatabase.Refresh()`를 호출한다. 실행 중인 프로젝트는 자동으로 검색한다. |
| `shot` | 연결된 Game View가 필요하다. 성공 시 `logs`에 PNG 경로가 남는다. 프레임이나 저장 오류도 로그에서 확인한다. |

Unity에 전송하는 명령에는 패키지 연결이 필요하다. CLI는 UI의 재생 상태별 버튼 제한을 모두 적용하지 않는다. 선택 프로젝트의 `play`, `stop`, `restart`는 먼저 화면 요청을 취소하고 `detach`를 보낸다. 이후 게임이 재생돼도 이 세 명령은 검수 창을 다시 연결하지 않는다. `sample`은 별도로 WebView가 탭을 선택하고 재생이나 연결을 요청한다.

- `activate`와 `sample`의 응답은 각각 `{"sent":"activate"}`, `{"sent":"sample"}`이다. 앱이 요청을 기록한 시점에 반환하므로 창 복원이나 샘플 재생 성공은 별도로 확인한다.
- Unity 제어 명령은 프로젝트별 64건 송신 큐에 명령을 넣은 후 `{"sent":"pause","path":"D:\\Games\\MyGame"}` 같은 응답이 온다. 이 응답에는 Unity의 실행 결과나 명령별 추적 ID가 없다. 특히 `step`과 `refresh`의 완료는 상태 목록만으로 판별하기 어렵다.
- 대상이 모호하거나 명령이 미지원이거나 연결 조건이 맞지 않으면 `error` 문자열 객체를 반환한다. 스크립트는 응답이 `{"error":`로 시작하면 종료 코드 1을 낸다. 잘못된 JSON 등은 서버가 응답 없이 연결을 닫을 수 있다.

## Unity ↔ LitePlay

[Bridge.cs](../unity-package/Runtime/Bridge.cs)의 에디터 초기화 코드가 `LitePlay.Desktop.2`에 연결한다. Windows 연결 제한은 700ms다. macOS는 `~/.LitePlay/desktop.sock`을 사용한다. 재시도 전 대기는 1.3초다. 수신 큐는 에디터 업데이트에서 처리하고 송신 큐는 별도 비동기 루프가 비운다. 연결 종료 시 분리를 큐에 넣고 송신 대기를 비운다. 어셈블리 재로드 전이나 에디터 종료 시 창과 연결을 닫는다.

| 방향과 type | 사용 필드와 의미 |
| --- | --- |
| Unity → LitePlay `hello` | `pid, path, version`에 프로세스 ID, 프로젝트 루트, Unity 버전을 담는다. LitePlay는 버전 협상 없이 경로별 현재 연결을 교체한다. |
| Unity → LitePlay `state` | `status, scene, fps, width, height, attached, texture`. 크기는 실제 프레임 기준이며 없으면 0이다. `attached`는 Windows 창의 부모 관계 또는 macOS 별도 창 존재 여부, `texture`는 공유 핸들 정수다. |
| Unity → LitePlay `log`, `error` | 각각 `level, message`와 `message`를 사용한다. 오류는 LitePlay의 프로젝트 오류 필드에도 저장된다. |
| LitePlay → Unity | `type, target, width`를 보낸다. `attach`는 Windows 호스트 HWND 정수(macOS는 1)와 폭을 쓰며 1080 이외의 폭은 1920으로 처리한다. `detach`는 대상을 지우고 창을 닫는다. 그 외 전송 명령은 `play`, `stop`, `restart`, `pause`, `resume`, `step`, `refresh`, `shot`이다. 창 숨김과 복원, 로그 조회, 샘플 선택은 앱이 담당한다. |

상태 보고 간격은 보통 0.5초이고 공유 핸들이 바뀌면 즉시 보고할 수 있다. 상태 우선순위는 컴파일 중 `compiling`, 비재생 `ready`, 일시 정지 `paused`, 재생 `playing`이다. FPS는 재생 중이며 일시 정지가 아닐 때 `1 / max(0.001, smoothDeltaTime)`을 반올림하고 그 외에는 0이다.

연결 직후에는 `waiting`이다. LitePlay는 약 1초마다 마지막 `state` 이후 경과 시간을 정수 초로 확인해 10보다 크면 다시 `waiting`으로 바꾼다. 이때 직전 `attached`와 FPS가 남을 수 있다. 연결이 끊기면 `attached`를 해제한다. 장면과 수치는 마지막 값이 남을 수 있다. 각 검색에서 실행이 확인된 미연결 프로젝트는 `cli` 상태다. 패키지 통신이 끊겨도 실행 중으로 검색된 항목은 `cli`로 남는다. 다음 검색에서 실행이 확인되지 않고 연결도 없으면 `offline`으로 바뀐다. CLI 목록에는 이전 기록도 남는다.

## WebView ↔ LitePlay

[app.js](../desktop/UI/app.js)가 `ready`를 보내면 [Tauri dispatch](../desktop/src/main.rs)가 `list, path, package, gitPackage, externalView, sample, sampleRequest, updates`를 반환한다. 이후 500ms 간격으로 snapshot을 요청한다. externalView는 별도 창 모드이고 sample은 디버깅 실행 시 자동 선택할 샘플 경로다. 요청이 없거나 로컬 샘플 경로를 찾지 못하면 `sample`은 null이다. WebView는 마지막 처리 번호보다 큰 최신 요청 하나를 처리한다. 여러 요청이 한 번의 조회 사이에 들어오면 합쳐질 수 있다. 목록은 CLI 필드에 `error, logs, packageInstalled`를 추가한다. packageInstalled는 연결 또는 패키지 등록이 확인되면 true, 미등록이면 false, 확인이 어려우면 null이다. 재생 상태는 별도 status로 표현한다. path는 선택 경로, package는 디스크 설치용 package.json 절대 경로이며 찾지 못하면 빈 문자열이다. gitPackage는 태그 고정 Git URL이다. 빌드 시 LITEPLAY_GIT_URL이 없거나 비어 있으면 Cargo의 저장소 주소와 버전으로 만든다.

[dispatch](../desktop/src/main.rs)는 `message.type`으로 요청을 구분한다. 다음 표에서 괄호 안 이름은 같은 객체의 필드다.

| 요청 | 처리 |
| --- | --- |
| `select(path,width,explicitView)` | 선택을 전환한다. 폭 1080만 세로이고 나머지는 가로다. 같은 탭에서 이미 요청한 연결은 explicitView가 false여도 유지한다. |
| `rect(x,y,w,h,blocked)` | 각 물리 픽셀 값을 0~65535로 제한한다. 미연결 또는 설치 대화상자가 열린 상태에서는 영역을 0으로 설정한다. |
| `hide(path)`, `show(path)` | 현재 선택과 요청 경로가 일치해야 한다. Windows 전용이다. |
| `clear`, `copy(text)` | 선택한 프로젝트의 메모리 로그를 비우거나 시스템 클립보드에 쓴다. |
| `play`, `pause`, `resume`, `stop`, `refresh` | 현재 UI의 재생 제어다. Rust는 추가로 `restart`, `step`, `shot`과 즉시 검색용 `scan`도 처리하지만 이 네 명령의 전용 버튼은 없다. |

빠른 복사는 gitPackage가 있으면 URL만, 없으면 디스크 설치 안내를 시스템 클립보드에 기록한다. 연결 방법 창에서는 패키지 경로가 있을 때 디스크 안내를 복사할 수 있다. 재생 버튼을 누르면 최대 20초간 시작 중으로 표시하며 재생·일시 정지 보고나 프로젝트 재선택으로 대기가 풀린다.

## 업데이트 계약

- WebView가 시작할 때와 이후 6시간마다 `checkUpdates`를 요청한다. 자동 확인 설정을 끄면 수동 요청만 보낸다. Rust는 동시 작업과 최근 확인 후 30초 이내의 조회를 거부한다. 조회 실패 시 직전 성공 결과를 유지하고 오류를 표시한다.
- `updates`에 앱 버전 `version`, 최신 버전 `latest`, 새 버전 유무 `available`, 배포 경로 여부 `installed`, 작업 `busy`(빈 문자열·check·download), 오류 `error`가 담긴다. `updateApp(version)`은 조회 결과의 버전과 일치해야 하며 다운로드 주소를 인수로 받지 않는다.
- Unity의 `state`에는 `packageVersion`과 `canUpdate`가 추가된다. WebView는 프로젝트별로 두 값과 `updateTarget, submitted, updateMessage`를 받는다. `updatePackage(path, version)`은 선택 프로젝트와 조회된 최신 버전이 일치해야 한다. `cancelUpdate(path)`는 제출 전까지만 허용한다. CLI로는 설치할 수 없다.
- 대기 중에는 최근 2초 안에 `ready`가 보고되어야 전송한다. 상태가 60초 넘게 끊기면 대기를 취소한다. 요청 후 180초 동안 새 버전 보고가 없으면 확인 지연을 안내한다. 이 시간 제한이 Unity의 작업을 중단시키지는 않는다.
- Unity는 `updatePackage`의 `version`으로 공식 저장소 주소를 구성하고 `Client.Add`를 호출한다. 실패하면 `updateError(message)`를 보낸다. 어셈블리 재로드 후 새 채널에서 목표 버전을 보고해도 성공으로 처리한다. 원래 0.1.0의 예외 경로는 [구조](02-architecture.md)를 참고한다.

## 저장 위치

| 위치 | 수명과 내용 |
| --- | --- |
| LitePlay 메모리 | 경로를 대소문자 구분 없이 관리한다. 프로젝트마다 최근 로그 80개를 보관한다. 지우기는 선택 프로젝트의 큐만 비운다. |
| Tauri WebView 프로필 | localStorage의 `last`와 `size:<프로젝트 경로>`에 마지막 선택과 프로젝트별 폭을 저장한다. 기본 폭은 1920이다. `autoCheck`는 on 또는 off이며 기본값은 on이다. |
| `~/.LitePlay/LitePlay.log` | 연결, 오류, 선택적 진단 기록을 추가한다. |
| Unity SessionState | `LitePlay.Restart`는 재시작 대기, Windows의 `LitePlay.PlayFocus.Views`는 기존 창의 ID와 포커스 설정을 보관한다. |
| Windows 창 속성 | `LitePlay.HiddenEditor.1`은 숨긴 창에 붙는다. 앱을 재시작해도 같은 창이 살아 있으면 발견할 수 있다. |
| 사용자 사진 폴더 | 사진 폴더 경로가 비어 있으면 홈 아래 `Pictures`를 쓴다. Unity가 RGB24로 읽어 `LitePlay-yyyyMMdd-HHmmss-fff.png`로 저장한다. 원래 활성 RenderTexture를 복구하고 임시 텍스처를 파기한다. |

별도 데이터베이스는 없다. 필드를 변경할 때는 양쪽 직렬화 코드와 UI, 기존 저장 키의 기본값을 함께 검토한다.
