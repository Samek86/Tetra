---
default: patch
---

The image viewer is much faster: a JPEG's embedded preview shows while the picture decodes, photos are decoded near the window size instead of whole, many more neighbours stay decoded (sized to the machine's memory, farthest evicted first), and flipping quickly no longer leaves every passed picture decoding or decodes the same file twice

<!-- ja -->
画像ビューアーが大幅に速くなりました。JPEGの埋め込みプレビューを先に表示し、写真は全体ではなくウィンドウサイズに合わせてデコードします。前後の画像をメモリ容量に応じて多く保持し（遠いものから破棄）、素早くめくっても通過した画像のデコードが残ったり同じファイルを二度デコードしたりしません

<!-- ko -->
이미지 뷰어가 훨씬 빨라졌습니다. JPEG 내장 미리보기를 먼저 표시하고, 사진은 전체가 아니라 창 크기에 맞춰 디코딩합니다. 이웃 사진을 메모리 용량에 맞게 더 많이 보관하고(먼 것부터 버림), 빠르게 넘겨도 지나친 사진의 디코딩이 남거나 같은 파일을 두 번 디코딩하지 않습니다

<!-- zh-TW -->
圖片檢視器快了許多：先顯示 JPEG 內嵌預覽，照片依視窗大小解碼而非整張解碼；依機器記憶體保留更多相鄰圖片（先淘汰最遠的），快速翻頁也不會留下已略過圖片的解碼或重複解碼同一檔案

<!-- zh-CN -->
图片查看器快了许多：先显示 JPEG 内嵌预览，照片按窗口大小解码而非整张解码；按机器内存保留更多相邻图片（先淘汰最远的），快速翻页也不会留下已略过图片的解码或重复解码同一文件

<!-- de -->
Der Bildbetrachter ist deutlich schneller: Die eingebettete JPEG-Vorschau erscheint, während das Bild dekodiert wird, Fotos werden nahe der Fenstergröße statt ganz dekodiert, viel mehr Nachbarn bleiben dekodiert (nach Speicher bemessen, die fernsten zuerst verworfen), und schnelles Blättern lässt keine Dekodierungen übersprungener Bilder zurück und dekodiert keine Datei zweimal

<!-- es -->
El visor de imágenes es mucho más rápido: la vista previa incrustada del JPEG se muestra mientras la imagen se decodifica, las fotos se decodifican cerca del tamaño de la ventana en vez de enteras, se conservan muchos más vecinos decodificados (según la memoria, descartando primero los más lejanos) y pasar rápido ya no deja decodificaciones de imágenes saltadas ni decodifica dos veces el mismo archivo

<!-- fr -->
La visionneuse d'images est bien plus rapide : l'aperçu intégré du JPEG s'affiche pendant le décodage, les photos sont décodées près de la taille de la fenêtre plutôt qu'en entier, bien plus de voisins restent décodés (selon la mémoire, les plus éloignés écartés d'abord), et feuilleter vite ne laisse plus de décodages d'images dépassées ni ne décode deux fois le même fichier

<!-- pt-BR -->
O visualizador de imagens ficou bem mais rápido: a prévia embutida do JPEG aparece enquanto a imagem decodifica, as fotos são decodificadas perto do tamanho da janela em vez de inteiras, muito mais vizinhos ficam decodificados (conforme a memória, os mais distantes descartados primeiro) e passar rápido não deixa decodificações de imagens puladas nem decodifica o mesmo arquivo duas vezes

<!-- ru -->
Просмотрщик изображений стал заметно быстрее: встроенный предпросмотр JPEG показывается, пока изображение декодируется, фотографии декодируются близко к размеру окна, а не целиком, соседних изображений сохраняется гораздо больше (по объёму памяти, самые дальние вытесняются первыми), а быстрое листание не оставляет декодирование пропущенных изображений и не декодирует один файл дважды

<!-- th -->
ตัวดูรูปภาพเร็วขึ้นมาก: แสดงตัวอย่างที่ฝังใน JPEG ขณะถอดรหัสรูปภาพ ถอดรหัสภาพใกล้ขนาดหน้าต่างแทนที่จะถอดทั้งภาพ เก็บภาพข้างเคียงที่ถอดรหัสแล้วได้มากขึ้นตามหน่วยความจำ (ทิ้งภาพที่ไกลที่สุดก่อน) และการพลิกเร็ว ๆ ไม่ทิ้งการถอดรหัสภาพที่ผ่านไปแล้วและไม่ถอดรหัสไฟล์เดิมสองครั้ง
