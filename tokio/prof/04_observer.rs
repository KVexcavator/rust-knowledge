// Патерн наблюдатель с async
/* 
[dependencies]
tokio = { version = "1", features = ["full"] }
futures = "0.3"
*/
// раньше в Rust нальзя было сделать такое
trait MyAsyncTrait {
    async fn do_thing();
}

// но, при обьявлении async компилятор все равно создает обертку из фьючерса для кода
// эквивалент async с типажами создавался явно

use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Weak},
};

use futures::future::join_all;

// Наблюдатель
pub trait Observer: Send + Sync {
    type Subject;
    type Output;

    fn observe<'a>(
        &'a self,
        subject: &'a Self::Subject,
    ) -> Pin<
        Box<
            dyn Future<Output = Self::Output> + Send + 'a
        >
    >;
}

// Объект, за которым наблюдают
pub struct Subject {
    observers: Vec<Weak<dyn Observer<Subject = Self, Output = ()>>>,
    state: String,
}

impl Subject {
    pub fn new(state: &str) -> Self {
        Self {
            observers: Vec::new(),
            state: state.into(),
        }
    }

    pub fn state(&self) -> &str {
        &self.state
    }

    pub fn change_state(&mut self, state: &str) {
        self.state = state.into();
    }
}

// Интерфейс объекта, поддерживающего наблюдателей
pub trait Observable {
    type Observer;

    fn update<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

    fn attach(&mut self, observer: Self::Observer);

    fn detach(&mut self, observer: Self::Observer);
}

impl Observable for Subject {
    type Observer =
        Arc<dyn Observer<Subject = Self, Output = ()>>;

    fn update<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {

        // Получаем сильные ссылки на живых наблюдателей.
        let observers: Vec<_> = self.observers
            .iter()
            .filter_map(|observer| observer.upgrade())
            .collect();

        // Создаём Future, который уведомит всех наблюдателей.
        Box::pin(async move {
            join_all(
                observers.iter().map(|observer| {
                    observer.observe(self)
                })
            )
            .await;
        })
    }

    fn attach(&mut self, observer: Self::Observer) {
        self.observers.push(Arc::downgrade(&observer));
    }

    fn detach(&mut self, observer: Self::Observer) {
        let target = Arc::downgrade(&observer);

        self.observers.retain(|item| {
            !Weak::ptr_eq(item, &target)
        });
    }
}

// Конкретный наблюдатель
#[derive(Clone)]
struct MyObserver {
    name: String,
}

impl MyObserver {
    fn new(name: &str) -> Self {
        Self {
            name: name.into(),
        }
    }
}

impl Observer for MyObserver {
    type Subject = Subject;
    type Output = ();

    fn observe<'a>(
        &'a self,
        subject: &'a Self::Subject,
    ) -> Pin<
        Box<
            dyn Future<Output = Self::Output> + Send + 'a
        >
    > {
        Box::pin(async move {
            use tokio::time::{sleep, Duration};

            println!(
                "{}: received state: {}",
                self.name,
                subject.state()
            );

            sleep(Duration::from_millis(100)).await;

            println!("{}: finished", self.name);
        })
    }
}

#[tokio::main]
async fn main() {
    let mut subject = Subject::new("Initial state");

    let observer1 = Arc::new(MyObserver::new("observer1"));
    let observer2 = Arc::new(MyObserver::new("observer2"));

    subject.attach(observer1.clone());
    subject.attach(observer2.clone());

    subject.change_state("New state");

    subject.update().await;
}
