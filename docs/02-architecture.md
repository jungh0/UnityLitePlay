# 창과 프레임의 흐름

[main.rs](../desktop/src/main.rs)가 Tauri WebView, 네이티브 스테이지, 공유 상태와 두 로컬 통신 채널을 초기화한다. [설정](../desktop/tauri.conf.json)은 1200 × 780, 최소 880 × 560 창과 번들에 포함할 UI를 정의한다. JS는 Tauri 명령으로 상태와 배치 정보를 주고받는다. 독립 브라우저용 서버는 없다.

## 실행 경로와 프로젝트 검색

`--no-discovery`로 실행하면 시작 시점, 주기 검사와 수동 검색 요청에서 프로세스 열거와 Unity CLI 호출을 건너뛴다. 패키지의 직접 연결은 계속 허용하므로 녹화 전에 다른 탭이 없는지 확인한다.

1. 실행 파일이 있는 디렉터리부터 상위로 최대 여섯 곳에서 `unity-package/package.json`을 찾는다. 처음 발견한 파일을 디스크 설치 안내에 쓴다. 그 패키지와 나란히 있는 `sample/Assets/InputLab.cs`가 있어야 샘플 자동 선택을 사용할 수 있다.
2. [discovery.rs](../desktop/src/discovery.rs)는 실행 중인 Unity 프로세스의 절대 경로 인수 `-projectPath`를 읽는다. CLI 결과의 `data.instances`에서 같은 PID의 절대 `projectPath`를 찾으면 그 값이 우선한다. 검색 중에는 다음 검색을 시작하지 않는다.
3. 직접 연결이 없을 때는 내장 패키지의 이름과 매니페스트, 잠금 파일을 확인한다. 매니페스트에서 삭제된 직접 의존성이 잠금 파일에만 남아 있으면 무시한다. 간접 의존성은 인정한다. 등록 여부와 실제 연결 여부는 별도 상태다.

## 프로젝트와 화면 선택

[ipc.rs](../desktop/src/ipc.rs)의 Tokio 작업이 [Bridge.cs](../unity-package/Runtime/Bridge.cs)에서 받는 상태와 [실행 중인 에디터 검색 결과](../desktop/src/discovery.rs)를 [LitePlay](../desktop/src/lite_play.rs)의 경로별 사전에 합친다. 연결이 교체되면 이전 채널의 메시지와 종료 처리가 새 연결 상태를 덮어쓰지 않는다.

[app.js](../desktop/UI/app.js)는 현재 목록에 마지막 선택 경로가 있으면 그 탭을 고른다. 없으면 `cli`가 아닌 첫 항목을 고르며, 모두 `cli`면 첫 항목을 고른다. 오프라인 항목은 상단 탭에서 제외하고 선택한 프로젝트가 사라지면 남은 항목에서 다시 고른다. 자동 선택은 화면을 붙이지 않는다. 예외적으로 개발자가 `--play-sample`을 지정하거나 실행 중인 앱에 `sample`을 요청하면 로컬 패키지 옆 sample 경로와 InputLab.cs를 확인하고, 해당 프로젝트가 준비되면 한 번만 재생 또는 연결한다.

| 조작 | 처리 |
| --- | --- |
| UI 재생 | 화면 요청을 기억하고 attach를 먼저 보낸다. 선택 프로젝트가 재연결되면 요청을 다시 보낸다. |
| 재생·일시 정지 중 목록 클릭, 방향 선택, 게임 연결 | 전용 창을 요청하고 가로 1920 × 1080 또는 세로 1080 × 1920을 적용한다. |
| 프로젝트 전환 | 이전 프로젝트에 detach를 보내고 새 프로젝트의 요청 여부를 결정한다. 기존 게임은 계속 재생된다. |
| Windows 눈 아이콘 또는 CLI hide/show | 연결 또는 검색으로 확인한 PID에서 Unity 메인 창만 숨기거나 표시한다. 탭 선택, 재생 상태와 Game View 연결은 유지한다. LitePlay 정상 종료 시 숨긴 창을 복구한다. |
| 정지 | 요청을 해제하고 정지를 보낸다. [CLI](04-protocol.md)는 선택 프로젝트의 재생·정지·재시작 전에 분리도 요청한다. |
| LitePlay 종료 | 분리 요청 후 표시를 해제한다. 100ms 후부터 Windows 자식 창이 분리될 때까지 최대 30회, 50ms씩 기다린다. |

## 표시와 제어

- 재생 버튼은 `ready`에서 시작하고 `playing`과 `paused`에서는 일시 정지와 재개로 바뀐다. 재생 시작 대기 중이거나 세 상태 밖이면 하단 재생·변경 반영 버튼이 비활성화된다. 컴파일 표시는 선택한 탭의 `compiling` 보고를 따른다.
- 콘솔은 선택 프로젝트의 로그를 보여 준다. 줄 시작이 `Exception`, `Error`, `Assert`이면 오류 표시가 켜진다. 확대 중 콘솔을 열면 일반 배치로 돌아간다.
- Windows에서 눈 아이콘은 선택한 프로젝트의 메인 창에만 동작한다. 숨김 표시는 창 속성에서 읽고, 종료할 때는 같은 속성이 붙은 Unity 창을 열거해 복원을 요청한다. 실제 완료 여부와 예외는 [제한](07-security-and-known-issues.md)을 참고한다.

## Windows 네이티브 경로

LitePlay가 요청한 재생은 Bridge.StartPlay를 거친다. [PlayFocus](../unity-package/Runtime/PlayFocus.cs)가 기존 PlayModeView의 인스턴스 ID와 재생 설정을 SessionState에 보관하고 재생 전환에 한해 PlayUnfocused로 바꾼다. 도메인이 다시 로드되어도 재생·편집 모드 진입 시 살아 있는 창의 설정을 복원한다. 요청 예외와 에디터 종료 시에도 복원을 시도한다. 이 재생 경로는 Unity를 다시 최소화하지 않는다. `activate`와 `sample` 명령이 LitePlay 자체에 요청하는 포커스는 별도다.

1. [CSS](../desktop/UI/style.css)는 상단 프로젝트 탭과 하단 재생 제어 사이에 가로·세로 비율을 유지한 스테이지를 배치한다. 화면 확대 시 상단과 콘솔을 숨기고 하단 제어를 유지한다. 확대 버튼이나 WebView의 Esc로 해제한다. UI가 스테이지 좌표에 devicePixelRatio를 곱해 물리 픽셀로 보낸다. 네이티브 창과 맞도록 위치와 크기에 전환 애니메이션을 적용하지 않는다.
2. [Stage](../desktop/src/stage.rs)가 [Display.cpp](../native/Display.cpp)의 Win32 호스트를 배치하고 WebView 영역을 잘라낸다. 연결 안내 창이 열리면 호스트를 숨긴다. [NativePreview.Open](../unity-package/Runtime/NativePreview.cs)은 부모 창 PID를 확인하고 새 Game View 팝업 하나를 식별해 삽입한다. 직접 입력은 Unity 창이 받는다.
3. D3D11에서 RenderTexture나 크기가 바뀌면 BindFrame으로 새 세대를 지정한다. 같은 프레임에서는 0.25초가 지나면 다시 제출할 수 있다. 렌더 콜백의 [Feed.cpp](../native/Feed.cpp)가 키 0을 즉시 얻을 때만 공유 텍스처에 복사하고 키 1을 반환한다. 키 0을 얻지 못하고 시간이 초과되면 그 복사를 건너뛴다.
4. Unity가 핸들을 보고하면 표시 코드가 호환 어댑터를 찾고 작업 스레드에서 키 1을 최대 16ms씩 기다린다. 복사 후 키 0을 반환하고 스왑 체인을 Present한다. DirectComposition이 실제 자식 창 위에 영상을 표시한다. 핸들이 바뀌거나 분리되면 기존 표시 객체를 닫는다.
5. 다른 그래픽 API에서는 삽입한 창만 사용한다. D3D11 공유 오류는 [별도 오류 경로](07-security-and-known-issues.md)로 처리한다.

## macOS 실험 경로

Unity가 ShowUtility로 별도의 Game View를 열고 화면과 입력을 소유한다. LitePlay에는 제어, 상태, 콘솔과 별도 창 안내가 표시된다. 사용자가 별도 창을 닫으면 현재 대상 요청을 해제한다. 다시 연결하려면 재생 중인 탭이나 연결 아이콘을 누른다. Win32 창 삽입과 Direct3D 코드, LitePlayFeed.dll은 사용하지 않는다. 두 플랫폼 모두 캡처는 Unity의 원본 RenderTexture를 사용한다.

## 업데이트 흐름

[업데이트 모듈](../desktop/src/updates.rs)이 백그라운드에서 공식 저장소의 최근 릴리스 최대 100개를 조회한다. 배포용 `v숫자.숫자.숫자` 태그 중 현재 플랫폼의 ZIP과 GitHub 해시가 있는 가장 높은 버전을 선택한다. 0.x 프리릴리스는 포함하며 초안과 1.x 이상 프리릴리스는 건너뛴다. 앱과 UPM의 버전이 같은 릴리스 계약을 사용한다.

앱 교체는 다운로드 후 같은 파일 시스템에 준비한 Windows 실행 파일이나 Mac 앱 번들에 한정한다. 새 프로세스는 기존 프로세스가 통신 채널을 닫을 때까지 최대 약 12초 재시도한다. 기존 앱은 평소와 같은 종료 처리를 거쳐 숨긴 에디터 창을 복원한다.

새 패키지는 [Bridge.cs](../unity-package/Runtime/Bridge.cs)가 설치 버전과 공식 Git 직접 의존성 여부를 보고한다. 패키지 버전 보고 기능이 없는 0.1.0에서는 정확한 공식 Git 주소가 매니페스트에 있는지 확인한다. 설치 버튼을 누르면 프로세스의 PID와 프로젝트 경로를 대조하고 기존 버전 주소만 임시 파일을 통해 교체한다. 마지막에 Unity에 새로 고침을 요청한다. Unity 6000.0.68f1에서는 프로젝트를 다시 열어야 변경된 Git 주소가 잠금 파일에 반영되고 패키지가 로드됐다. 원본 내용이 바뀌었거나 파일이 읽기 전용 또는 링크인 경우 교체하지 않는다.
