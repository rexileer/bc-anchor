use sha2::{Sha256, Digest};
use chrono::Utc;
use hex;

// ============================================================================
// БЛОК - основа блокчейна
// ============================================================================
#[derive(Debug, Clone)]
struct Block {
    // Данные, которые хранит блок (в реальном блокчейне это транзакции)
    data: String,
    
    // Хеш предыдущего блока (это связывает блоки в цепочку)
    previous_hash: String,
    
    // Хеш текущего блока (вычисляется на основе всех данных блока)
    hash: String,
    
    // Временная метка создания блока
    timestamp: i64,
    
    // Nonce - число, которое мы подбираем при майнинге
    // (Proof of Work - доказательство работы)
    nonce: u64,
}

impl Block {
    // Создаем новый блок
    fn new(data: String, previous_hash: String) -> Block {
        let timestamp = Utc::now().timestamp();
        let mut block = Block {
            data,
            previous_hash,
            hash: String::new(), // Пока пустой, вычислим после майнинга
            timestamp,
            nonce: 0,
        };
        
        // Вычисляем хеш блока
        block.hash = block.calculate_hash();
        block
    }
    
    // Вычисляем хеш блока
    // Хеш = SHA256(предыдущий_хеш + данные + время + nonce)
    fn calculate_hash(&self) -> String {
        let input = format!("{}{}{}{}", 
            self.previous_hash, 
            self.data, 
            self.timestamp, 
            self.nonce
        );
        
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        let result = hasher.finalize();
        
        // Преобразуем результат в строку из 16-ричных символов
        hex::encode(result)
    }
    
    // Майнинг блока (Proof of Work)
    // Мы ищем такой nonce, чтобы хеш блока начинался с определенного количества нулей
    // Это требует вычислительной работы, отсюда "Proof of Work"
    fn mine_block(&mut self, difficulty: usize) {
        // Создаем строку, которая должна быть в начале хеша (например, "0000" для difficulty=4)
        let target = "0".repeat(difficulty);
        
        println!("⛏️  Начинаем майнинг блока...");
        
        // Пробуем разные nonce, пока не найдем подходящий
        while !self.hash.starts_with(&target) {
            self.nonce += 1;
            self.hash = self.calculate_hash();
            
            // Показываем прогресс каждые 10000 попыток
            if self.nonce % 10000 == 0 {
                println!("  Попытка {}: {}", self.nonce, &self.hash[..20]);
            }
        }
        
        println!("✅ Блок добыт! Nonce: {}, Hash: {}", self.nonce, self.hash);
    }
}

// ============================================================================
// БЛОКЧЕЙН - цепочка блоков
// ============================================================================
struct Blockchain {
    // Вектор (массив) блоков
    chain: Vec<Block>,
    
    // Сложность майнинга (количество нулей в начале хеша)
    difficulty: usize,
}

impl Blockchain {
    // Создаем новый блокчейн
    fn new() -> Blockchain {
        let mut blockchain = Blockchain {
            chain: Vec::new(),
            difficulty: 6, // Хеш должен начинаться с 4 нулей (например, "0000abc...")
        };
        
        // Создаем первый блок (genesis block)
        // У него нет предыдущего блока, поэтому previous_hash = "0"
        blockchain.create_genesis_block();
        blockchain
    }
    
    // Создаем первый блок (genesis block)
    fn create_genesis_block(&mut self) {
        let genesis = Block::new(
            "Генезис блок - первый блок в цепочке".to_string(),
            "0".to_string(), // У первого блока нет предыдущего
        );
        self.chain.push(genesis);
    }
    
    // Получаем последний блок в цепочке
    fn get_latest_block(&self) -> &Block {
        &self.chain[self.chain.len() - 1]
    }
    
    // Добавляем новый блок в блокчейн
    fn add_block(&mut self, data: String) {
        // Получаем хеш последнего блока
        let previous_hash = self.get_latest_block().hash.clone();
        
        // Создаем новый блок
        let mut new_block = Block::new(data, previous_hash);
        
        // Майним блок (подбираем nonce)
        new_block.mine_block(self.difficulty);
        
        // Добавляем блок в цепочку
        self.chain.push(new_block);
        println!("\n📦 Блок добавлен в блокчейн!\n");
    }
    
    // Проверяем, валидна ли цепочка блоков
    // Валидация: каждый блок должен ссылаться на правильный предыдущий блок
    fn is_chain_valid(&self) -> bool {
        // Проверяем все блоки, начиная со второго (первый - genesis)
        for i in 1..self.chain.len() {
            let current_block = &self.chain[i];
            let previous_block = &self.chain[i - 1];
            
            // Проверяем, что хеш текущего блока правильный
            if current_block.hash != current_block.calculate_hash() {
                println!("❌ Блок {} имеет неверный хеш!", i);
                return false;
            }
            
            // Проверяем, что текущий блок ссылается на правильный предыдущий
            if current_block.previous_hash != previous_block.hash {
                println!("❌ Блок {} ссылается на неверный предыдущий блок!", i);
                return false;
            }
        }
        
        println!("✅ Блокчейн валиден!");
        true
    }
    
    // Выводим информацию о блокчейне
    fn print_chain(&self) {
        println!("\n🔗 === БЛОКЧЕЙН ===\n");
        for (i, block) in self.chain.iter().enumerate() {
            println!("📦 Блок #{}", i);
            println!("   Данные: {}", block.data);
            
            // Безопасно обрезаем хеш для красивого вывода
            let prev_hash_display = if block.previous_hash.len() > 20 {
                &block.previous_hash[..20]
            } else {
                &block.previous_hash
            };
            println!("   Предыдущий хеш: {}...", prev_hash_display);
            
            println!("   Хеш: {}", block.hash);
            println!("   Nonce: {}", block.nonce);
            println!("   Время: {}", block.timestamp);
            println!();
        }
    }
}

// ============================================================================
// ГЛАВНАЯ ФУНКЦИЯ - демонстрация работы блокчейна
// ============================================================================
fn main() {
    println!("🚀 Создаем новый блокчейн...\n");
    
    // Создаем новый блокчейн
    let mut blockchain = Blockchain::new();
    
    // Добавляем несколько блоков
    println!("Добавляем первый блок...");
    blockchain.add_block("Алиса отправляет 10 BTC Бобу".to_string());
    
    println!("Добавляем второй блок...");
    blockchain.add_block("Боб отправляет 5 BTC Чарли".to_string());
    
    println!("Добавляем третий блок...");
    blockchain.add_block("Чарли отправляет 2 BTC Алисе".to_string());

    println!("Добавляем четвертый блок...");
    blockchain.add_block("Джек отправляет 1 BTC Бобу".to_string());

    println!("Добавляем пятый блок...");
    blockchain.add_block("Элис отправляет 3 BTC Джеку".to_string());
    
    // Выводим всю цепочку
    blockchain.print_chain();
    
    // Проверяем валидность
    println!("\n🔍 Проверяем валидность блокчейна...");
    blockchain.is_chain_valid();
    
    // Демонстрируем, что блокчейн защищен от изменений
    println!("\n🔒 Демонстрация защиты блокчейна:");
    println!("Попробуем изменить данные во втором блоке...");
    
    // Если бы мы могли изменять блоки напрямую, это бы сломало цепочку
    // Но в реальном блокчейне это невозможно без пересчета всех последующих блоков
    
    println!("\n✨ Демонстрация завершена!");
}

