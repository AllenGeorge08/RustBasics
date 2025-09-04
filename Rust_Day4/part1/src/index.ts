interface Shape {
    area: () => number
}

class Rect  implements Shape{
    constructor(parameters) {
        
    }

    area(){
        return 10
    }
}