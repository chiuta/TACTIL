# TACTIL — 촉각 출력 계층: 점자 형식(BRF, Unicode), 디스플레이, 점자 프린터, 터치스크린 진동을 다루며, 번역에는 louis-rs를 사용해요.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · **한국어** · [中文](README.zh.md)

버전: 0.1.0-alpha.1 · 최종 업데이트: 2026-11-22

🌐 https://tactil.chiuta.ro

## 상태

초기 골격(pre-alpha) 단계예요. 워크스페이스는 빌드되고 CI에서 테스트가 통과해요. 계획된 모든 기능은 `docs/issues/`에 있는 열린 작업이에요.

## 계획된 범위

- 6점 및 8점 점자 셀: 모든 BRF 문자를 점 조합에 대응시키고 표로 문서화해요.
- 페이지 레이아웃: 줄당 셀 수, 페이지당 줄 수, 그리고 셀 그룹을 절대 나누지 않는 줄 바꿈.
- 쪽 나눔(form feed)과 설정 가능한 줄 끝을 지원하는 BRF 라이터, 그리고 PEF(Portable Embosser Format) 라이터.
- 선택형 백엔드: `louis-rs`를 통한 텍스트-셀 변환, BRLTTY/BrlAPI를 통한 점자 디스플레이 출력.
- 터치스크린 진동 타이밍 모델(ATINGERE 코어)과 래스터 이미지로 만드는 촉각 그래픽.

이 중 아직 구현된 것은 없어요. 각 항목은 `docs/issues/`에 있는 열린 작업이에요.

## 빌드 및 테스트

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## 기여하기

`CONTRIBUTING.md`를 읽고, `docs/issues/`에서 `good first issue` 라벨이 붙은 작업을 골라 pull request를 열어 주세요. 너무 작은 기여는 없어요. 표의 한 줄, 테스트 하나, 번역 하나도 소중한 기여예요.

## 독립 구현

공개된 사양서와 교재를 바탕으로 작성했어요. 제3자의 소스 코드는 전혀 복사하지 않았어요(`CLEANROOM.md` 참고).

<!-- fff:quality:start -->
## 품질과 보안

**Lighthouse** (2026-12-18; v12.8.2; 모바일 에뮬레이션, 압축 없는 로컬 서버): 성능 97 · 접근성 100 · 권장사항 100 · SEO 92.

점수는 압축 없는 로컬 서버에서 측정했어요. 다른 호스트에서는 결과가 다를 수 있어요.

**실시간 품질 페이지:** 페이지 주소에 `?calitate`를 추가하면 (또는 주소 뒤에 `#calitate`를 붙이면) 원형 점수 표시, 사용 중인 브라우저에서 측정한 성능 검사, 보안 검사 (HTTPS, Content-Security-Policy, 쿠키, 서드파티 호스트 등)를 볼 수 있어요.

- **Content-Security-Policy:** 페이지가 스크립트에 대해 엄격한 정책을 선언하고 있고, `unsafe-inline`도 `unsafe-eval`도 허용하지 않아요.
- **선언된 외부 연결 없음:** 페이지가 외부 호스트로의 연결을 선언하지 않아요 (egress: none).
- **취약점 신고:** `SECURITY.md`를 참고해 주세요.
- **의존성 업데이트:** Dependabot이 활성화되어 있어요 (`.github/dependabot.yml`).

최신 검사 (포맷팅, 린팅, 테스트, 의존성 감사)의 자세한 내용은 메인 README에 있어요.
<!-- fff:quality:end -->

## 라이선스

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## 후원

Trade-free: 추적도 광고도 없어요. 도움이 되었다면 작가를 후원해 주세요: https://buymeacoffee.com/echo.of.the.strings
