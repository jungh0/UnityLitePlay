# LitePlay 문서

Rust와 Tauri로 만든 로컬 데스크톱 앱이다. Unity 패키지가 실제 Game View를 소유하고 입력을 받는다. Windows에서는 앱 안에, macOS 실험 경로에서는 Unity 별도 창에 표시한다.

배포 ZIP에는 앱과 설치용 패키지, CLI와 안내 문서가 들어 있다. 이 문서의 소스 링크와 개발용 실행 파일은 저장소에서 사용할 수 있다.

처음에는 [한국어 설치와 첫 재생](../README.ko.md) 또는 [English](../README.md) → [창과 프레임의 흐름](02-architecture.md) → [명령과 상태](04-protocol.md) 순으로 읽는다.

| 할 일 | 확인할 곳 |
| --- | --- |
| 앱만 실행, 샘플 열기, 배포 ZIP 만들기 | [Windows 실행 파일 세 가지](../README.ko.md#샘플로-바로-디버깅) |
| 기여 전 테스트와 GitHub 태그 게시 | [기여와 릴리스](../CONTRIBUTING.md) |
| 화면 배치, 입력, 해상도 변경 | [Tauri와 Game View](02-architecture.md) |
| PowerShell 자동화, 메시지 추가, 저장 데이터 확인 | [로컬 통신과 저장 형식](04-protocol.md) |
| DLL 교체, 앱 게시, 빈 화면 진단 | [빌드와 문제 해결](06-development-and-deployment.md) |
| Unity 버전 변경, 명령 누락, 로그 공유 | [제한과 위험](07-security-and-known-issues.md) |
| 담당 파일 찾기, 변경 검토 | [색인](08-file-index.md) · [관리 정책](09-documentation-maintenance.md) · [변경 이력](CHANGELOG.md) |

## 검토 기준

2026-12-13 기준으로 Git에 첫 커밋이 없어 현재 작업 트리를 전수 검토했다. [파일 색인](08-file-index.md)에 코드·문서·설정과 바이너리 확인 범위를 구분했다. 구현과 테스트가 보여 주는 동작을 본문에 쓰고, 운영상 권고는 [알려진 제한](07-security-and-known-issues.md)에 구분했다. 비밀 값과 개인 경로는 예시에 넣지 않는다.

0.1.0 프리뷰에서는 Windows Unity 6000.0.68f1에서 샘플 자동 재생, 1920 × 1080 연결과 클릭·스페이스 입력을 확인했다. [시연 영상](media/demo.gif)은 다른 프로젝트 검색을 끄고 실제 앱에서 기록했다. macOS 실기와 GitHub 게시 결과는 검증 범위 밖이다.
