import sys
from PySide6.QtWidgets import (QApplication, QMainWindow, QWidget, 
                               QVBoxLayout, QLineEdit)
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtCore import QUrl

# ====================================================================
# === TUTAJ WPISZ STARTOWY ADRES URL ===
# Zmień poniższy link na ten, który ma się otwierać po uruchomieniu.
# Pamiętaj, aby adres był w cudzysłowie, np. "https://www.onet.pl"
# ====================================================================
START_URL = "http://localhost:3000"  # <--- ZMIEŃ TEN LINK


# Styl CSS dla ciemnego motywu
DARK_STYLE = """
QWidget {
    background-color: #2b2b2b;
    color: #f0f0f0;
}
QLineEdit {
    background-color: #3c3f41;
    border: 1px solid #555;
    border-radius: 4px;
    padding: 5px;
    font-size: 14px;
}
QLineEdit:focus {
    border: 1px solid #0078d7;
}
"""

class SimpleBrowser(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Prosta Przeglądarka")
        self.setGeometry(100, 100, 1280, 720)

        self.central_widget = QWidget()
        self.setCentralWidget(self.central_widget)
        
        self.layout = QVBoxLayout(self.central_widget)
        self.layout.setContentsMargins(5, 5, 5, 5)
        self.layout.setSpacing(5)

        self.url_bar = QLineEdit()
        self.url_bar.setPlaceholderText("Wpisz adres URL i naciśnij Enter...")
        self.url_bar.returnPressed.connect(self.navigate_to_url)
        
        self.browser = QWebEngineView()
        # Ładujemy stronę startową zdefiniowaną na górze pliku
        self.browser.setUrl(QUrl(START_URL))

        self.layout.addWidget(self.url_bar)
        self.layout.addWidget(self.browser)

    def navigate_to_url(self):
        url_text = self.url_bar.text()
        if not url_text.startswith("http://") and not url_text.startswith("https://"):
            url_text = "https://" + url_text
        self.browser.setUrl(QUrl(url_text))

if __name__ == "__main__":
    app = QApplication(sys.argv)
    app.setStyleSheet(DARK_STYLE)
    
    window = SimpleBrowser()
    window.show()
    
    sys.exit(app.exec())