---
default: patch
---

Image viewer speed fixes from an adversarial review: enlarging the window no longer blocks the zoomed full decode, pictures cached at a smaller window size are upgraded when shown in a bigger window, zooming while the EXIF preview stands in keeps the same magnification when the picture arrives, thumbnails and the full decode are exact again instead of smaller than asked, a crafted EXIF preview header cannot force a huge allocation, and stale queued work never reads a cloud placeholder unasked

<!-- ja -->
画像ビューアーの速度改善に対する敵対的レビューの修正：ウィンドウを大きくしてもズーム時のフルデコードが塞がれなくなり、小さいウィンドウでキャッシュされた画像は大きいウィンドウで表示するときにアップグレードされ、EXIFプレビュー表示中のズームは本画像が届いても同じ倍率を保ち、サムネイルとフルデコードは要求より小さくならず正確になり、細工されたEXIFプレビューヘッダーで巨大な確保を強いられず、古いキュー作業がクラウドのプレースホルダーを勝手に読むこともありません

<!-- ko -->
이미지 뷰어 속도 개선 적대적 리뷰 수정: 창을 키워도 확대용 전체 디코딩이 막히지 않고, 작은 창에서 캐시된 사진은 큰 창에서 보여줄 때 업그레이드되며, EXIF 미리보기 중 확대는 본 사진이 도착해도 같은 배율을 유지하고, 썸네일과 전체 디코딩은 요구보다 작아지지 않고 정확해지며, 조작된 EXIF 미리보기 헤더로 거대한 할당을 강제할 수 없고, 낡은 대기 작업이 클라우드 플레이스홀더를 함부로 읽지 않습니다

<!-- zh-TW -->
圖片檢視器速度改善的對抗性審查修正：放大視窗不再阻擋縮放時的全尺寸解碼，在小視窗快取的圖片在大視窗顯示時會升級，EXIF 預覽期間的縮放在本圖到達後保持相同倍率，縮圖與全尺寸解碼恢復精確而非小於要求，偽造的 EXIF 預覽標頭無法迫使巨大配置，過期的排隊工作也不會擅自讀取雲端預留位置

<!-- zh-CN -->
图片查看器速度改进的对抗性审查修正：放大窗口不再阻挡缩放时的全尺寸解码，在小窗口缓存的图片在大窗口显示时会升级，EXIF 预览期间的缩放在本图到达后保持相同倍率，缩略图与全尺寸解码恢复精确而非小于要求，伪造的 EXIF 预览标头无法迫使巨大分配，过期的排队工作也不会擅自读取云占位文件

<!-- de -->
Korrekturen zur Bildbetrachter-Beschleunigung nach adversarialer Prüfung: Ein vergrößertes Fenster blockiert die gezoomte Volldekodierung nicht mehr, in einem kleineren Fenster zwischengespeicherte Bilder werden im größeren Fenster aufgewertet, Zoomen während der EXIF-Vorschau behält dieselbe Vergrößerung, wenn das Bild ankommt, Miniaturen und die Volldekodierung sind wieder exakt statt kleiner als verlangt, ein gefälschter EXIF-Vorschau-Header kann keine riesige Zuweisung erzwingen, und veraltete Warteschlangenarbeit liest keine Cloud-Platzhalter ungefragt

<!-- es -->
Correcciones de la aceleración del visor de imágenes tras una revisión adversarial: agrandar la ventana ya no bloquea la decodificación completa al acercar, las fotos guardadas en una ventana menor se mejoran al mostrarse en una mayor, acercar mientras se muestra la vista previa EXIF mantiene el mismo aumento cuando llega la foto, las miniaturas y la decodificación completa vuelven a ser exactas en vez de menores de lo pedido, una cabecera de vista previa EXIF manipulada no puede forzar una asignación enorme y el trabajo en cola obsoleto nunca lee un marcador de nube sin pedirlo

<!-- fr -->
Corrections de l'accélération de la visionneuse d'images après un examen adversarial : agrandir la fenêtre ne bloque plus le décodage complet au zoom, les photos mises en cache dans une fenêtre plus petite sont améliorées dans une plus grande, zoomer pendant l'aperçu EXIF garde le même grossissement à l'arrivée de la photo, les vignettes et le décodage complet sont de nouveau exacts au lieu d'être plus petits que demandé, un en-tête d'aperçu EXIF trafiqué ne peut pas forcer une énorme allocation, et le travail en file périmé ne lit jamais un espace réservé cloud sans demande

<!-- pt-BR -->
Correções da aceleração do visualizador de imagens após revisão adversarial: ampliar a janela não bloqueia mais a decodificação completa ao aproximar, fotos guardadas numa janela menor são melhoradas ao aparecer numa maior, aproximar durante a prévia EXIF mantém a mesma ampliação quando a foto chega, miniaturas e a decodificação completa voltam a ser exatas em vez de menores que o pedido, um cabeçalho de prévia EXIF adulterado não pode forçar uma alocação enorme e trabalho enfileirado obsoleto nunca lê um espaço reservado da nuvem sem pedir

<!-- ru -->
Исправления ускорения просмотрщика изображений после состязательной проверки: увеличение окна больше не блокирует полное декодирование при зуме, фотографии из меньшего окна улучшаются в большем, зум во время предпросмотра EXIF сохраняет то же увеличение по прибытии фотографии, миниатюры и полное декодирование снова точны, а не меньше запрошенного, поддельный заголовок предпросмотра EXIF не может вынудить огромное выделение, а устаревшая работа в очереди никогда не читает облачный заполнитель без спроса

<!-- th -->
การแก้ไขการเร่งความเร็วตัวดูรูปภาพหลังการตรวจสอบเชิงโต้แย้ง: การขยายหน้าต่างไม่ปิดกั้นการถอดรหัสเต็มเมื่อซูมอีกต่อไป รูปที่แคชในหน้าต่างเล็กจะถูกอัปเกรดเมื่อแสดงในหน้าต่างใหญ่ การซูมระหว่างตัวอย่าง EXIF จะรักษากำลังขยายเดิมเมื่อรูปจริงมาถึง ภาพย่อและการถอดรหัสเต็มกลับมาตรงตามที่ขอแทนที่จะเล็กกว่า ส่วนหัวตัวอย่าง EXIF ที่ปลอมแปลงไม่สามารถบังคับการจัดสรรขนาดมหึมาได้ และงานในคิวที่ล้าสมัยจะไม่อ่านตัวยึดตำแหน่งคลาวด์โดยไม่ได้รับอนุญาต
