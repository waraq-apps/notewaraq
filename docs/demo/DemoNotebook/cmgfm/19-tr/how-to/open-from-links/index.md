---
id: 13f1efd82bdfa6158e75
title: "Bağlantıdan bir sayfa açmak"
order: 90
created: 2026-10-18T00:00:00Z
updated: 2026-10-18T00:00:00Z
tags: []
---

## Planlanan: NoteWaraq'ı açan bağlantılar

NoteWaraq'ın bir tarayıcıdan, e-postadan, sohbetten ya da başka bir uygulamadan belirli bir defter sayfasını
açan bağlantıları desteklemesi planlanıyor. İşletim sistemi NoteWaraq'ı başlatmak ve ona açılacak sayfayı
vermek için `notewaraq:` bağlantı türünü kullanacak. İşletim sisteminize ve tarayıcınıza bağlı olarak,
uygulama açılmadan önce onay istenebilir.

Bu özellik **henüz kullanılamaz**. NoteWaraq şu anda `notewaraq:` türünü işletim sisteminize kaydetmiyor ve
dış bir bağlantıyı sayfasına giderek işlemiyor. Bir NoteWaraq sayfa bağlantısını kopyalamak, bugün bir
tarayıcıdan açılabileceği anlamına gelmez.

## Kaydın planlanan işleyişi

- **Windows kurulum programı:** kurulum sırasında NoteWaraq'ı kaydeder ve NoteWaraq kaldırıldığında bu kaydı siler.
- **Windows taşınabilir ZIP:** çalıştırmayı seçtiğiniz ayrı bir **NoteWaraq bağlantılarını kaydet** eylemi ve
  bunu geri almanın bir yolu sağlanır. Yalnızca ZIP'i açmak bağlantıyı kaydetmez.
- **macOS:** bağlantı türü NoteWaraq uygulama paketinde bildirilir.
- **Linux:** bağlantı türü için bir masaüstü uygulama ilişkisi kurulur.

Kayıt yalnızca işletim sistemine bir bağlantıyı hangi uygulamanın alabileceğini söyler. NoteWaraq ayrıca
eşleşen defteri ve sayfayı bulmalı, uygulama zaten çalışırken bağlantıları işlemeli ve bir defter ya da sayfa
bulunamadığında bunu açıkça anlatmalıdır. Bu işleyiş de planlanan özelliğin bir parçasıdır.

*Bu sayfa bir yapay zekâ modeli tarafından çevrildi. Düzeltmeler memnuniyetle karşılanır.*
