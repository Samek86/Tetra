---
default: patch
---

Updates are now verified with Tetra's own signing key: a downloaded update installs only with a valid minisign signature from the key built into Tetra, checked again before it goes in however long it waited. Direct downloads must come from GitHub, and an update download stops at the size GitHub reported (512 MiB at most). The README and system-changes notes now describe the hourly update check accurately; it can be turned off in Settings.

<!-- ja -->
更新は Tetra 独自の署名鍵で検証されるようになりました。ダウンロードした更新は、Tetra に組み込まれた鍵による有効な minisign 署名がある場合にのみインストールされ、待機時間がどれだけ長くても、インストール直前にもう一度検証されます。直接ダウンロードは GitHub からのものである必要があり、更新のダウンロードは GitHub が報告したサイズ（最大 512 MiB）で停止します。README と system-changes の記述が、1 時間ごとの更新チェックについて正確になりました。このチェックは設定でオフにできます。

<!-- ko -->
이제 업데이트는 Tetra 자체 서명 키로 검증됩니다. 다운로드한 업데이트는 Tetra에 내장된 키의 유효한 minisign 서명이 있을 때만 설치되며, 아무리 오래 기다렸더라도 설치 직전에 다시 확인합니다. 직접 다운로드는 GitHub에서 와야 하며 업데이트 다운로드는 GitHub가 보고한 크기(최대 512 MiB)에서 멈춥니다. README와 system-changes 안내에 시간별 업데이트 확인이 정확하게 설명되며 설정에서 끌 수 있습니다.

<!-- zh-TW -->
更新現在以 Tetra 自己的簽署金鑰驗證：下載的更新只有具備 Tetra 內建金鑰的有效 minisign 簽章才會安裝，無論等待多久，安裝前都會再次驗證。直接下載必須來自 GitHub，更新下載會在 GitHub 回報的大小（上限 512 MiB）停止。README 與 system-changes 現在正確說明每小時的更新檢查；可在設定中關閉。

<!-- zh-CN -->
更新现在以 Tetra 自己的签名密钥验证：下载的更新只有具备 Tetra 内置密钥的有效 minisign 签名才会安装，无论等待多久，安装前都会再次验证。直接下载必须来自 GitHub，更新下载会在 GitHub 报告的大小（上限 512 MiB）停止。README 与 system-changes 现在正确说明每小时的更新检查；可在设置中关闭。

<!-- de -->
Updates werden jetzt mit Tetras eigenem Signaturschlüssel überprüft: Ein heruntergeladenes Update wird nur mit einer gültigen minisign-Signatur des in Tetra integrierten Schlüssels installiert, die vor der Installation erneut geprüft wird, unabhängig davon, wie lange es zuvor bereits bereitlag. Direkte Downloads müssen von GitHub stammen, und der Download eines Updates wird bei Erreichen der von GitHub gemeldeten Größe abgebrochen (höchstens 512 MiB). Die README-Datei und die Hinweise zu Systemänderungen beschreiben die stündliche Updateprüfung jetzt korrekt; sie kann in den Einstellungen deaktiviert werden.

<!-- es -->
Las actualizaciones ahora se verifican con la propia clave de firma de Tetra: una actualización descargada solo se instala con una firma minisign válida de la clave integrada en Tetra, y esta se vuelve a comprobar antes de instalarla, independientemente del tiempo que haya esperado. Las descargas directas deben proceder de GitHub, y la descarga de una actualización se detiene al alcanzar el tamaño indicado por GitHub (512 MiB como máximo). El README y las notas de cambios del sistema ahora describen con precisión la comprobación de actualizaciones cada hora; esta puede desactivarse en Configuración.

<!-- fr -->
Les mises à jour sont désormais vérifiées avec la clé de signature propre à Tetra : une mise à jour téléchargée n’est installée qu’avec une signature minisign valide émise par la clé intégrée à Tetra, vérifiée à nouveau avant l’installation, quel que soit le temps pendant lequel elle est restée en attente. Les téléchargements directs doivent provenir de GitHub et le téléchargement d’une mise à jour s’arrête à la taille indiquée par GitHub (512 Mio au maximum). Le README et les notes sur les modifications système décrivent désormais avec exactitude la recherche de mises à jour effectuée toutes les heures ; elle peut être désactivée dans Paramètres.

<!-- pt-BR -->
As atualizações agora são verificadas com a própria chave de assinatura do Tetra: uma atualização baixada só é instalada com uma assinatura minisign válida da chave incorporada ao Tetra, verificada novamente antes da instalação, independentemente do tempo de espera. Downloads diretos devem vir do GitHub, e o download de uma atualização é interrompido ao atingir o tamanho informado pelo GitHub (512 MiB no máximo). O README e as notas de alterações do sistema agora descrevem com precisão a verificação horária de atualizações; ela pode ser desativada nas Configurações.

<!-- ru -->
Обновления теперь проверяются с помощью собственного ключа подписи Tetra: загруженное обновление устанавливается только при наличии действительной подписи minisign, созданной ключом, встроенным в Tetra, которая повторно проверяется перед установкой, сколько бы времени обновление ни ожидало. Прямые загрузки должны выполняться с GitHub, а загрузка обновления прекращается по достижении размера, сообщённого GitHub (не более 512 MiB). README и заметки об изменениях в системе теперь точно описывают ежечасную проверку обновлений; её можно отключить в разделе «Параметры».
